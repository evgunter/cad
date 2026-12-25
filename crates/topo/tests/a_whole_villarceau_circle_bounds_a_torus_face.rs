//! **A whole Villarceau circle bounds a torus face**, through public
//! Euler doors alone (PR 4227's confirming review). `mvfs` seeds a lone
//! vertex on the torus's outer equator, `set_face_surface` puts the face
//! on the torus, and `mef` at the lone loop closes one edge on the whole
//! circle. The mint then stores both halves' focal-section rows — the
//! closed loop's joint is the `(±1, ±1)` winding the loop invariant
//! admits — and tier 3 reads the body clean, on either family. An arc of
//! the circle bounds a smaller face, whose cover the last row reads.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{EdgeCurveSpec, Pcurve};
use geom_core::{Band, Point3, Tol, Vec3};
use topo::Body;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};

#[test]
fn a_whole_villarceau_circle_closes_one_edge_on_a_torus_face() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (big, r) = (2.0_f64, 0.7_f64);
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let tilt = (r / big).asin();
    for family in [1.0_f64, -1.0] {
        let lean = x.cross(z) * tilt.cos() + z * (family * tilt.sin());
        let center = Point3::new(r, 0.0, 0.0);
        let carrier = geom::Curve3::circle(center, x.cross(lean), geom_core::Size::fixture(big), x);
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(center + x * big, geom_brep::FaceSense::ALONG)
            .unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Torus {
                    frame: geom::Frame::new(Point3::origin(), z, x),
                    ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let made = body
            .mef(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(carrier),
                    0.0,
                    core::f64::consts::TAU,
                )
                .unwrap(),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap_or_else(|e| {
                panic!(
                    "family {family}: the closed Villarceau edge: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        topo::mint_pcurves(&mut body, tol).unwrap_or_else(|e| {
            panic!(
                "family {family}: the mint refuses: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        for he in [made.he_plus, made.he_minus] {
            let row = body
                .pcurve(he)
                .unwrap_or_else(|| panic!("family {family}: {he:?} has no row"));
            assert!(
                matches!(row.pcurve(), Pcurve::FocalSection(_)),
                "family {family}: a focal-section row: {:?}",
                row.pcurve()
            );
        }
        let findings = topo::pcurves::validate_pcurves(&body, band);
        assert!(
            findings.is_empty(),
            "family {family}: tier 3 reads the body clean: {findings:?}"
        );
    }
}

/// **A torus face with a Villarceau side covers the rectangle its images
/// span**: the triangle on the torus between an arc of the circle from the
/// outer equator, a meridian back to the equator and the equator, on either
/// family. Its points lie in its cover, which stops short of the tube on
/// every side; the rest of the torus, the other face, keeps the tube.
///
/// *Breaks if* a focal-section image's side is not read, or the whole tube
/// is read for it.
#[test]
fn a_torus_triangle_with_a_villarceau_side_lies_in_its_cover() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (big, r) = (2.0_f64, 0.7_f64);
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let origin = Point3::origin();
    let tilt = (r / big).asin();
    let circle = |at, axis, radius, from| {
        geom::Curve3::circle(at, axis, geom_core::Size::fixture(radius), from)
    };
    for family in [1.0_f64, -1.0] {
        let lean = x.cross(z) * tilt.cos() + z * (family * tilt.sin());
        let slant = circle(origin + x * r, x.cross(lean), big, x);
        // The chart place of the arc's point at `t`.
        let place = |t: f64| {
            let p = slant.eval(t);
            let out = p.x.hypot(p.y) - big;
            (p.y.atan2(p.x), p.z.atan2(out))
        };
        let end = 0.8;
        let (u, v) = place(end);
        let radial = Vec3::new(u.cos(), u.sin(), 0.0);
        let meridian = circle(origin + radial * big, radial.cross(z * -family), r, radial);
        let equator = circle(origin, z, big + r, x);
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(slant.eval(0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let surface = geom::Surface::Torus {
            frame: geom::Frame::new(origin, z, x),
            ring: geom::RingTorus::fixture(big, r, tol),
        };
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let arc = |carrier, t0, t1| EdgeCurveSpec::arc_of_circle(carrier, t0, t1).unwrap();
        let up = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                slant.eval(end),
                arc(geom_brep::StatedCurve::new(slant.clone()), 0.0, end),
                tol,
            )
            .unwrap();
        let down = body
            .mev(
                MevSite::Fan {
                    he1: up.he_minus,
                    he2: up.he_minus,
                },
                equator.eval(u),
                arc(geom_brep::StatedCurve::new(meridian), -v.abs(), 0.0),
                tol,
            )
            .unwrap();
        let closed = body
            .mef(
                MefSite::Chords {
                    he1: down.he_minus,
                    he2: up.he_plus,
                },
                arc(geom_brep::StatedCurve::new(equator), u, 0.0),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        topo::mint_pcurves(&mut body, tol).unwrap();
        assert!(
            matches!(
                body.pcurve(up.he_plus).unwrap().pcurve(),
                Pcurve::FocalSection(_)
            ),
            "family {family}: a focal-section row"
        );
        // The triangle runs counter-clockwise in the chart on one family
        // from the seed's face and on the other from the new one.
        let (inside, rest) = if family > 0.0 {
            (seed.face, closed.face)
        } else {
            (closed.face, seed.face)
        };
        let cover = topo::face_cover(&body, inside, band).unwrap();
        for i in 0..=40 {
            let (u, v) = place(end * f64::from(i) / 40.0);
            for k in 0..=10 {
                let p = surface.eval(u, v * f64::from(k) / 10.0);
                let off = cover.nearest_from(&geom::cover::Site::Point(p));
                assert!(
                    off <= 1e-12,
                    "family {family}: {p:?} stands {off:e} off the cover"
                );
            }
        }
        // An image may stand the band `ε` off its edge, so the window is
        // widened by the angle of that chord, at most `π·ε` along the tube.
        let past = 1e-12 + 4.0 * tol.eps();
        let (lo, hi) = cover.range_along(Point3::origin(), z * family);
        assert!(
            lo.abs() < past && (hi - r * v.abs().sin()).abs() < past,
            "family {family}: the triangle's cover runs {lo}..{hi} up the axis"
        );
        let whole = topo::face_cover(&body, rest, band)
            .unwrap()
            .range_along(Point3::origin(), z);
        assert!(
            whole.0 < -0.69 && whole.1 > 0.69,
            "family {family}: the rest's cover runs {whole:?} up the axis"
        );
    }
}
