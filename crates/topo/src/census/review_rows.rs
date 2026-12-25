//! Review probes of PR 11075 (not for merging).
#![allow(clippy::unwrap_used, clippy::print_stdout)]
use super::depth_gap::{apart_in_depth, face_read, gaps_in_depth};
use crate::boxes::sweep_pad_width;
use crate::seat::Seat;
use crate::test_support_fixtures as fx;
use crate::{Body, entity::FaceKey};
use geom::cover::Around;
use geom_core::{Band, Point3, RigidMotion, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A near-flat cone whose rims stand within the tolerance of it: a wall that
/// crosses it is read apart from it.
#[test]
fn review_a_near_flat_cone_with_rims_in_tolerance() {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!(
        "REVIEW pads {:e} band {:e}..{:e}",
        2.0 * sweep_pad_width(band()).get(),
        band().zero(),
        band().escalate()
    );
    for k in [5.0, 20.0, 40.0, 60.0, 100.0, 400.0] {
        for off in [0.0, 0.5, -0.5, 0.9, -0.9] {
            let (cone, f) = fx::seamless_cone_band_off(off * eps, (0.0, k), 1.0 / k, 2.0 / k, tol);
            let read = face_read(&cone, f, band()).unwrap();
            let axis = read.cover().about()[0];
            let (lo, hi) = read.cover().range_about(&axis);
            let sup = read.cover().support(Vec3::unit_x());
            for (what, r) in [("inner", 1.0 + 40.0 * eps), ("outer", 2.0 - 40.0 * eps)] {
                let mut wall = Body::<f64>::new();
                let w = fx::cyl_wall_sheet(
                    &mut wall,
                    fx::CylFrame::canonical(r),
                    (0.2, 1.4),
                    (-0.5, 0.5),
                    tol,
                );
                let rw = face_read(&wall, w, band()).unwrap();
                let apart = apart_in_depth((&cone, f, &read), (&wall, w, &rw), band());
                println!(
                    "REVIEW slope {k} off {off} eps, {what} wall 40 eps inside the ring: apart {apart}; cover radii 1 {:+.1} eps, 2 {:+.1} eps, support along x 2 {:+.1} eps",
                    (lo - 1.0) / eps,
                    (hi - 2.0) / eps,
                    (sup - 2.0) / eps
                );
            }
        }
    }
}

type Made = (String, Body<f64>, FaceKey, Vec<Point3<f64>>);

fn turned(
    rho: impl Fn(f64) -> f64,
    (z0, z1): (f64, f64),
    (u0, u1): (f64, f64),
) -> Vec<Point3<f64>> {
    let n = 14;
    (0..=n)
        .flat_map(|i| (0..=2 * n).map(move |j| (i, j)))
        .map(|(i, j)| {
            let z = z0 + (z1 - z0) * f64::from(i) / f64::from(n);
            let u = u0 + (u1 - u0) * f64::from(j) / f64::from(2 * n);
            Point3::new(rho(z) * u.cos(), rho(z) * u.sin(), z)
        })
        .collect()
}

fn made(r: &mut Rng) -> Made {
    let tol = Tol::witness();
    let tau = core::f64::consts::TAU;
    match (r.unit() * 5.0) as u32 {
        0 => {
            let (a, z) = (r.range(0.1, 1.5), r.range(0.2, 1.5));
            let z = z / a.tan().max(1.0);
            let (b, f) = fx::cone_cap(a, z, tol);
            (
                format!("cap {a} {z}"),
                b,
                f,
                turned(|h| h * a.tan(), (0.0, z), (0.0, tau)),
            )
        }
        1 | 2 => {
            let k = r.range(0.1, 6.0);
            let (z0, z1) = {
                let a = r.range(0.1, 1.0) / k.max(1.0);
                (a, a + r.range(0.1, 1.0) / k.max(1.0))
            };
            let (b, f) = fx::seamless_cone_band_on((0.0, k), z0, z1, tol);
            (
                format!("band {k} {z0} {z1}"),
                b,
                f,
                turned(|h| h * k, (z0, z1), (0.0, tau)),
            )
        }
        3 => {
            let (rad, u0, h) = (r.range(0.2, 1.5), r.range(0.0, 3.0), r.range(0.2, 1.5));
            let u1 = u0 + r.range(0.3, 2.5);
            let mut b = Body::<f64>::new();
            let f = fx::cyl_wall_sheet(
                &mut b,
                fx::CylFrame::canonical(rad),
                (u0, u1),
                (0.0, h),
                tol,
            );
            (
                format!("wall {rad}"),
                b,
                f,
                turned(|_| rad, (0.0, h), (u0, u1)),
            )
        }
        _ => {
            // A band's end disc: a plane face bounded by a circle.
            let (k, z0) = (r.range(0.1, 3.0), r.range(0.1, 1.0));
            let (b, f) = fx::seamless_cone_band_on((0.0, k), z0, z0 + 0.5, tol);
            let g = b
                .faces()
                .map(|(g, _)| g)
                .find(|&g| {
                    g != f
                        && face_read(&b, g, band())
                            .is_some_and(|x| x.cover().support(Vec3::unit_z()) < z0 + 0.1)
                })
                .unwrap();
            let pts = (0..=12)
                .flat_map(|i| (0..24).map(move |j| (i, j)))
                .map(|(i, j)| {
                    let (q, u) = (k * z0 * f64::from(i) / 12.0, tau * f64::from(j) / 24.0);
                    Point3::new(q * u.cos(), q * u.sin(), z0)
                })
                .collect();
            (format!("disc {} {z0}", k * z0), b, g, pts)
        }
    }
}

/// Real faces, posed: every depth gap is at most the sampled distance.
#[test]
fn review_posed_faces_gap() {
    let mut r = fuzz::start("review::posed_faces");
    let (mut positive, mut closest, mut cones) = (0, f64::INFINITY, 0);
    let pads = 2.0 * sweep_pad_width(band()).get();
    for case in 0..fuzz::scaled(1500) {
        let (a, b) = (made(&mut r), made(&mut r));
        let axis = if case % 2 == 0 {
            Vec3::unit_z()
        } else {
            Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0))
        };
        let by = if case % 2 == 0 {
            Vec3::new(0.0, 0.0, r.range(-1.0, 1.0))
        } else {
            Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0))
                * r.range(0.0, 3.0)
        };
        let flip = case % 4 == 2;
        let axis = if flip { Vec3::unit_x() } else { axis };
        let angle = if flip {
            core::f64::consts::PI
        } else {
            r.range(0.0, 6.0)
        };
        let Some(m) = motion(axis, angle, by) else {
            continue;
        };
        let (ra, rb) = (
            face_read(&a.1, a.2, band()).unwrap(),
            face_read(&b.1, b.2, band()).unwrap(),
        );
        let gap = gaps_in_depth(
            (Seat::own(&a.1), a.2, &ra),
            (Seat::at(&b.1, m), b.2, &rb),
            band(),
        )
        .fold(f64::NEG_INFINITY, f64::max)
            + pads;
        // Samples lie on the covers' own sites' ranges too.
        for (m_, rd) in [(&a, &ra), (&b, &rb)] {
            for s in ra.cover().about().into_iter().chain(rb.cover().about()) {
                let (lo, hi) = rd.cover().range_about(&s);
                for &x in &m_.3 {
                    let d = match s {
                        Around::Meridian(c) => c.offset(x),
                        Around::Line(l) => l.distance(x),
                        _ => continue,
                    };
                    assert!(
                        lo - 1e-12 <= d && d <= hi + 1e-12,
                        "case {case} {} {d} [{lo}, {hi}]; {}",
                        m_.0,
                        fuzz::replay()
                    );
                }
            }
        }
        if gap <= 0.0 {
            continue;
        }
        positive += 1;
        let seat = Seat::at(&b.1, m);
        let ys: Vec<_> = b.3.iter().map(|&y| seat.point(y)).collect();
        let d =
            a.3.iter()
                .flat_map(|&x| ys.iter().map(move |&y| (x - y).norm()))
                .fold(f64::INFINITY, f64::min);
        closest = closest.min(d - gap);
        if a.0.starts_with('c') || a.0.starts_with("band") {
            cones += 1;
        }
        assert!(
            gap <= d + 1e-12,
            "case {case} {} | {}: gap {gap} distance {d}; {}",
            a.0,
            b.0,
            fuzz::replay()
        );
    }
    println!("REVIEW posed: {positive} gaps, {cones} off a cone, least slack {closest:e}");
}

fn motion(axis: Vec3<f64>, angle: f64, by: Vec3<f64>) -> Option<RigidMotion<f64>> {
    if axis.norm() < 0.1 {
        return None;
    }
    RigidMotion::rotation_then_translation(geom_core::UnitVec3::squared(axis), angle, by).ok()
}

/// Bands of every slope with rims anywhere within the tolerance: the face's
/// own points, on its cone between its rims' feet, against the face's cover.
#[test]
fn delta_a_bands_points_against_its_face_cover() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut r = fuzz::start("review::delta_band");
    let mut worst = f64::NEG_INFINITY;
    for case in 0..fuzz::scaled(400) {
        let k = 10f64.powf(r.range(-2.0, 7.0));
        let off = r.range(-0.98, 0.98) * eps;
        let (r0, r1) = (r.range(0.2, 1.0), r.range(1.1, 2.0));
        if r1 / k > 1e3 || (r1 - r0) / k < 100.0 * eps {
            continue;
        }
        let (b, f) = fx::seamless_cone_band_off(off, (0.0, k), r0 / k, r1 / k, tol);
        let read = face_read(&b, f, band()).unwrap();
        let (sn, cs) = k.atan().sin_cos();
        let foot = |rho: f64| {
            let h = rho / k - off;
            if h > 0.0 {
                h * cs + rho * sn
            } else {
                rho * sn - h * cs
            }
        };
        let (s0, s1) = (foot(r0), foot(r1));
        let mut sites = read.cover().about();
        sites.push(Around::Point(Point3::new(0.4, 0.1, -0.3)));
        for i in 0..=10 {
            let s = s0 + (s1 - s0) * f64::from(i) / 10.0;
            for j in 0..12 {
                let t = f64::from(j) * 0.55;
                let x = Point3::new(s * sn * t.cos(), s * sn * t.sin(), off + s * cs);
                for site in &sites {
                    let (lo, hi) = read.cover().range_about(site);
                    let m = match site {
                        Around::Meridian(c) => c.offset(x),
                        Around::Line(l) => l.distance(x),
                        Around::Point(q) => (x - *q).norm(),
                        _ => continue,
                    };
                    let past = (lo - m).max(m - hi);
                    worst = worst.max(past / eps);
                    assert!(
                        past <= 3.0 * eps + 1e-13,
                        "case {case} slope {k} off {off:e}: past {past:e}; {}",
                        fuzz::replay()
                    );
                }
                for e in [
                    Vec3::unit_x(),
                    Vec3::unit_y(),
                    Vec3::unit_z(),
                    -Vec3::unit_z(),
                ] {
                    let past = (x - Point3::origin()).dot(e) - read.cover().support(e);
                    worst = worst.max(past / eps);
                    assert!(
                        past <= 3.0 * eps + 1e-13,
                        "case {case} support slope {k}: {past:e}"
                    );
                }
            }
        }
    }
    println!("REVIEW delta band: worst past the cover {worst} eps");
}

/// The cone of slope `k` about `z`, apex at the origin, between its cuts by
/// `z = m·x + c`, `c` each of `cs`: one face on two closed ellipses.
fn tilted_band(k: f64, m: f64, cs: [f64; 2], tol: Tol) -> (Body<f64>, FaceKey) {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
    let n = (1.0 + m * m).sqrt();
    let end = |c: f64| {
        let x = k * c / (1.0 - k * m);
        Point3::new(x, 0.0, m * x + c)
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(end(cs[0]), FaceSense::ALONG).unwrap();
    let cone = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Cone {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    half_angle: geom::HalfAngle::fixture(k.atan()),
                },
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let mut rim = |body: &mut Body<f64>, c: f64, up: f64| {
        let (x1, x2) = (k * c / (1.0 - k * m), -k * c / (1.0 + k * m));
        let xc = 0.5 * (x1 + x2);
        let (a, b) = (
            0.5 * (x1 - x2) * n,
            ((k * (m * xc + c)).powi(2) - xc * xc).sqrt(),
        );
        let frame = |s: f64| {
            geom::Frame::new(
                Point3::new(xc, 0.0, m * xc + c),
                Vec3::new(-m / n, 0.0, 1.0 / n) * s,
                Vec3::new(1.0 / n, 0.0, m / n),
            )
        };
        let plane = body.add_surface(Surface::Plane { frame: frame(up) });
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            frame(-up),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        (
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(cone, plane),
                    selector: geom_brep::CurveSelector::Witness(
                        carrier.eval(core::f64::consts::PI),
                    ),
                },
                carrier,
                param_start: 0.0,
                param_end: core::f64::consts::TAU,
            },
            plane,
        )
    };
    let shared = |key| FaceSurface::Shared {
        key,
        sense: FaceSense::ALONG,
    };
    let (low, pl) = rim(&mut body, cs[0], -1.0);
    let cap = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            low,
            shared(pl),
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: cap.he_plus,
                he2: cap.he_plus,
            },
            end(cs[1]),
            tol,
        )
        .unwrap();
    let (top, pt) = rim(&mut body, cs[1], 1.0);
    body.mef(
        MefSite::Chords {
            he1: strut.he_minus,
            he2: strut.he_minus,
        },
        top,
        shared(pt),
        tol,
    )
    .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    (body, seed.face)
}

/// A pin through a conical bore cut by tilted planes.
#[test]
fn delta_a_pin_in_a_bore_cut_askew() {
    let tol = Tol::witness();
    let mut wrong = 0;
    for k in [0.3f64, 1.0, 3.0] {
        for lean in [0.0, 0.1, 0.3, 0.5, 0.7] {
            let (b, f) = tilted_band(k, lean / k, [1.0 / k, 2.0 / k], tol);
            let read = face_read(&b, f, band()).unwrap();
            let axis = read.cover().about()[0];
            let (lo, hi) = read.cover().range_about(&axis);
            let (least, most) = (1.0 / (1.0 + lean), 2.0 / (1.0 - lean));
            let mut line = format!(
                "REVIEW bore slope {k} plane {:.0} deg: radii {least:.3}..{most:.3} read {lo:.3}..{hi:.3}; pin apart at",
                (lean / k).atan().to_degrees()
            );
            for part in [0.5, 0.8, 0.9, 0.99] {
                let mut wall = Body::<f64>::new();
                let w = fx::cyl_wall_sheet(
                    &mut wall,
                    fx::CylFrame::canonical(part * least),
                    (0.2, 1.4),
                    (-9.0, 9.0),
                    tol,
                );
                let rw = face_read(&wall, w, band()).unwrap();
                let apart = apart_in_depth((&b, f, &read), (&wall, w, &rw), band());
                wrong += usize::from(!apart);
                line += &format!(" {part}: {apart}");
            }
            println!("{line}");
        }
    }
    println!("REVIEW bore: {wrong} of 60 not answered");
}
