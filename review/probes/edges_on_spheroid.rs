//! Review probe (report branch only): one carrier against one spheroid at
//! the pcurve doors and the edge certificate. Prints tables; asserts
//! nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Conic as _, Curve3, Surface};
use geom_brep::{PcurveCache, chart_pcurve_over};
use geom_core::{Band, Point3, Size, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

struct On {
    frame: geom::Frame<f64>,
    a: f64,
    c: f64,
}

impl On {
    fn new((a, c): (f64, f64), tilted: bool, far: f64) -> Self {
        let frame = if tilted {
            let axis = Vec3::new(0.3, -0.4, 0.8).normalize();
            geom::Frame::new(
                Point3::new(0.4 + far, -0.7, 0.3),
                axis,
                axis.cross(Vec3::new(1.0, 0.2, 0.1)).normalize(),
            )
        } else {
            geom::Frame::new(Point3::new(far, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x())
        };
        Self { frame, a, c }
    }

    fn surface(&self) -> Surface<f64> {
        if self.a == self.c {
            return Surface::Sphere {
                frame: self.frame,
                radius: geom::Radius::fixture(self.a, Tol::witness()),
            };
        }
        Surface::Spheroid {
            frame: self.frame,
            radii: geom::SpheroidRadii::fixture(self.a, self.c, Tol::witness()),
        }
    }

    fn stretched(&self, s: Vec3<f64>) -> Vec3<f64> {
        let f = &self.frame;
        (f.u_ref() * s.x + f.v_ref() * s.y) * self.a + f.axis() * (s.z * self.c)
    }

    /// The section that is the stretch of the unit sphere's circle
    /// `s·n = k`, grown by `grow` metres in each semi-axis and lifted
    /// `lift` along the spheroid's axis: a circle where `n` is the axis.
    fn section(&self, n: Vec3<f64>, k: f64, grow: f64, lift: f64) -> Option<Curve3<f64>> {
        let n = n.normalize();
        let r = (1.0 - k * k).sqrt();
        let centre = self.frame.origin() + self.stretched(n * k) + self.frame.axis() * lift;
        let level = n.cross(Vec3::new(0.0, 0.0, 1.0));
        if level.norm() < 1e-300 {
            let radius = self.a * r + grow;
            return Some(Curve3::circle(
                centre,
                self.frame.axis(),
                Size::fixture(radius),
                self.frame.u_ref(),
            ));
        }
        let across = level.normalize();
        let up = n.cross(across);
        let (p, q) = (self.stretched(across * r), self.stretched(up * r));
        if self.a == self.c {
            return Some(Curve3::circle(
                centre,
                p.cross(q).normalize(),
                Size::fixture(p.norm() + grow),
                p.normalize(),
            ));
        }
        Curve3::ellipse(
            centre,
            p.cross(q).normalize(),
            Size::fixture(p.norm() + grow),
            Size::fixture(q.norm() + grow),
            p.normalize(),
        )
        .ok()
    }
}

fn said<E: core::fmt::Debug, V>(r: &Result<V, E>) -> String {
    match r {
        Ok(_) => "ok".into(),
        Err(e) => {
            let s = format!("{e:?}");
            let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
            s.chars().take(110).collect()
        }
    }
}

/// The image and its certificate, and the edge certificate beside the
/// carrier's own plane, over `span`.
fn read(carrier: &Curve3<f64>, s: &Surface<f64>, span: (f64, f64)) -> (String, String, String) {
    let got = catch_unwind(AssertUnwindSafe(|| {
        let image = chart_pcurve_over(carrier, span.0, span.1, s, band());
        let certified = match &image {
            Ok(image) => said(&PcurveCache::certify(image.clone(), span.0, span.1, carrier, s, band())),
            Err(_) => "-".into(),
        };
        let conic = carrier.conic().unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(carrier.eval(0.0), conic.axis(), conic.semi_diameters().0.normalize()),
        };
        let limbs = geom_brep::analytic_edge_limbs(carrier, span, s, &plane, band());
        (
            match &image {
                Ok(p) => format!("image {}", format!("{p:?}").chars().take(12).collect::<String>()),
                Err(_) => format!("NO IMAGE {}", said(&image)),
            },
            certified,
            said(&limbs),
        )
    }));
    got.unwrap_or_else(|_| ("PANIC".into(), "PANIC".into(), "PANIC".into()))
}

const SHAPES: [(f64, f64); 11] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 10.0),
    (10.0, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (1e-3, 0.1),
    (0.1, 1e-3),
    (5.0, 500.0),
    (500.0, 5.0),
    (1.0, 1.001),
];

/// Claim 7, the half "no parallel or meridian is refused".
#[test]
fn parallels_and_meridians_are_read() {
    println!("## parallels and meridians, eps {:e}", Tol::witness().eps());
    for radii in SHAPES {
        for (tilted, far) in [(false, 0.0), (true, 0.0), (true, 900.0)] {
            let on = On::new(radii, tilted, far);
            let s = on.surface();
            let mut cases: Vec<(String, Curve3<f64>, (f64, f64))> = Vec::new();
            for k in [0.0, 0.3, -0.7, 0.99, 0.999999, -0.999999999] {
                let c = on.section(Vec3::new(0.0, 0.0, 1.0), k, 0.0, 0.0).unwrap();
                cases.push((format!("parallel k={k}"), c.clone(), (0.0, 1.0)));
                cases.push((format!("parallel k={k} whole"), c, (0.0, core::f64::consts::TAU)));
            }
            for az in [0.0f64, 0.7, 3.0] {
                let n = Vec3::new(az.cos(), az.sin(), 0.0);
                if let Some(c) = on.section(n, 0.0, 0.0, 0.0) {
                    for span in [(0.2, 1.0), (0.0, core::f64::consts::FRAC_PI_2), (1.0, 2.5), (-0.5, 0.5), (0.0, core::f64::consts::PI)] {
                        cases.push((format!("meridian az={az} {span:?}"), c.clone(), span));
                    }
                } else {
                    println!("{radii:?} tilted {tilted} far {far} | meridian az={az} | no ellipse minted");
                }
            }
            for (name, carrier, span) in cases {
                let (image, certified, limbs) = read(&carrier, &s, span);
                let flag = if image.starts_with("image") && certified == "ok" && limbs == "ok" { "read" } else { "REFUSED" };
                println!("{radii:?} tilted {tilted} far {far} | {name} | {flag} | {image} | certify {certified} | limbs {limbs}");
            }
        }
    }
}

/// Claim 7, the half "no aslant edge is read as one": sections whose
/// plane leans off a parallel's or a meridian's.
#[test]
fn aslant_sections_are_refused() {
    let eps = Tol::witness().eps();
    println!("## aslant sections, eps {eps:e}");
    for radii in SHAPES {
        let on = On::new(radii, true, 0.0);
        let s = on.surface();
        for lean in [1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 1e-2, 0.3] {
            let cases = [
                ("parallel leant", Vec3::new(lean, 0.0, 1.0), 0.3),
                ("equator leant", Vec3::new(lean, 0.0, 1.0), 0.0),
                ("meridian leant", Vec3::new(1.0, 0.2, lean), 0.0),
                ("meridian off the axis", Vec3::new(1.0, 0.2, 0.0), lean),
            ];
            for (name, n, k) in cases {
                let Some(carrier) = on.section(n, k, 0.0, 0.0) else {
                    println!("{radii:?} | {name} by {lean:e} | no ellipse minted");
                    continue;
                };
                // How far the section stands from the parallel or the
                // meridian it leans off, about.
                let off = lean * radii.0.max(radii.1);
                let (image, certified, limbs) = read(&carrier, &s, (0.2, 1.0));
                let flag = if image.starts_with("image") && certified == "ok" { "READ" } else { "refused" };
                println!("{radii:?} | {name} by {lean:e} (~{:.1e} eps off) | {flag} | {image} | certify {certified} | limbs {limbs}", off / eps);
            }
        }
    }
}

/// Claim 1 at one edge: a parallel or a meridian moved off its spheroid.
#[test]
fn edges_off_the_spheroid() {
    let eps = Tol::witness().eps();
    println!("## a carrier off its spheroid, eps {eps:e}");
    for radii in SHAPES {
        let on = On::new(radii, true, 0.0);
        let s = on.surface();
        for (name, n, k, span) in [
            ("equator", Vec3::new(0.0, 0.0, 1.0), 0.0, (0.0, 1.0)),
            ("parallel 0.3", Vec3::new(0.0, 0.0, 1.0), 0.3, (0.0, 1.0)),
            ("parallel 0.9", Vec3::new(0.0, 0.0, 1.0), 0.9, (0.0, 1.0)),
            ("parallel 0.9999", Vec3::new(0.0, 0.0, 1.0), 0.9999, (0.0, 1.0)),
            ("meridian", Vec3::new(1.0, 0.2, 0.0), 0.0, (0.2, 1.0)),
            ("meridian over a pole", Vec3::new(1.0, 0.2, 0.0), 0.0, (1.0, 2.5)),
        ] {
            for mult in [1.5, 3.0, 5.0, 11.0, 20.0, 100.0] {
                for sign in [1.0, -1.0] {
                    let d = sign * mult * eps;
                    for (how, grow, lift) in [("grown", d, 0.0), ("lifted", 0.0, d)] {
                        let Some(carrier) = on.section(n, k, grow, lift) else {
                            continue;
                        };
                        let (image, certified, limbs) = read(&carrier, &s, span);
                        let pcurve = image.starts_with("image") && certified == "ok";
                        let flag = match (pcurve, limbs == "ok") {
                            (true, true) => "BOTH ACCEPT",
                            (true, false) => "pcurve accepts",
                            (false, true) => "limbs accept",
                            (false, false) => "refused",
                        };
                        println!("{radii:?} | {name} {how} {:+}eps | {flag} | {image} | certify {certified} | limbs {limbs}", sign * mult);
                    }
                }
            }
        }
    }
}

/// Claim 2's twin: the sphere's own answers on the rows the spheroids
/// refuse, sizes 1e-3 to 500.
#[test]
fn the_sphere_twin() {
    println!("## the sphere's twin, eps {:e}", Tol::witness().eps());
    for radii in [(1e-3, 1e-3), (1.0, 1.0), (10.0, 10.0), (100.0, 100.0), (500.0, 500.0)] {
        for (tilted, far) in [(false, 0.0), (true, 0.0), (true, 900.0)] {
            let on = On::new(radii, tilted, far);
            let s = on.surface();
            let mut cases: Vec<(String, Curve3<f64>, (f64, f64))> = Vec::new();
            for k in [0.0, 0.3, -0.7, 0.99, 0.999999, -0.999999999] {
                let c = on.section(Vec3::new(0.0, 0.0, 1.0), k, 0.0, 0.0).unwrap();
                cases.push((format!("parallel k={k}"), c.clone(), (0.0, 1.0)));
                cases.push((format!("parallel k={k} whole"), c, (0.0, core::f64::consts::TAU)));
            }
            for az in [0.0f64, 0.7, 3.0] {
                let n = Vec3::new(az.cos(), az.sin(), 0.0);
                let c = on.section(n, 0.0, 0.0, 0.0).unwrap();
                for span in [(0.2, 1.0), (1.0, 2.5), (0.0, core::f64::consts::PI)] {
                    cases.push((format!("meridian az={az} {span:?}"), c.clone(), span));
                }
            }
            for (name, carrier, span) in cases {
                let (image, certified, limbs) = read(&carrier, &s, span);
                let flag = if image.starts_with("image") && certified == "ok" && limbs == "ok" { "read" } else { "REFUSED" };
                println!("{radii:?} tilted {tilted} far {far} | {name} | {flag} | {image} | certify {certified} | limbs {limbs}");
            }
        }
    }
}
