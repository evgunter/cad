//! **The circle arm's `kappa_drift` against the sampled drift of
//! `κ_rel`** (`crates/geom-brep/README.md`, "How far `κ_rel` drifts along a
//! circle"): on circles that lie on a surface as a parallel, as a
//! meridian, as a Villarceau circle, or that only touch it along a short
//! arc in no principal direction, each of them also off by up to 1e-2.
//!
//! Every span of the 9-sample schedule is walked, and
//! `|κ_rel(t) − κ_rel(tᵢ)|` (`tᵢ` the span's left sample) must stay
//! within the stated drift, at `f64` and, as a definite lower bound
//! against the bound's lower end, at `Interval`. The bound supposes the
//! circle within the band of each surface, so each row's band is as wide
//! as its circle's own sampled distance.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Curve3, Surface};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

const SPANS: u32 = 8;
const PER_SPAN: u32 = 12;

fn perp(x: Vec3<f64>, a: Vec3<f64>) -> Vec3<f64> {
    x - a * x.dot(a)
}

/// One row: two surfaces, a circle, and the span of it that is walked.
struct Row {
    family: &'static str,
    label: String,
    pair: [Surface<f64>; 2],
    circle: Curve3<f64>,
    span: (f64, f64),
}

impl Row {
    fn at(&self, i: u32, k: u32) -> f64 {
        let (t0, t1) = self.span;
        t0 + (t1 - t0) * f64::from(i * PER_SPAN + k) / f64::from(SPANS * PER_SPAN)
    }

    /// The band the row's circle stands within of both surfaces.
    fn band(&self) -> Band {
        let mut off: f64 = 1e-13;
        for j in 0..=SPANS * PER_SPAN {
            let p = self.circle.eval(self.at(0, j));
            for s in &self.pair {
                off = off.max(geom_brep::implicit_residual(s, p).abs());
            }
        }
        Band::new(1.1 * off, 11.0 * off).unwrap()
    }

    /// The worst sampled `|Δκ_rel|` over a span from its left sample, as a
    /// fraction of the stated `kappa_drift`, at `f64`. `noise` is what the
    /// sampled curvatures round by. `None` where the bound states no finite
    /// drift, which claims nothing.
    fn ratio_f64(&self, noise: f64) -> Option<f64> {
        let [s1, s2] = &self.pair;
        let stated = geom_brep::tangent_span_bounds(
            s1,
            s2,
            &self.circle,
            self.span,
            geom_brep::CERT_SAMPLES,
            self.band(),
        )
        .unwrap()
        .kappa_drift;
        let kappa = |t: f64| {
            let (p, tau) = self.circle.ders1(t);
            geom_brep::tangent_jet(s1, s2, p, tau).kappa_rel
        };
        let mut worst: f64 = 0.0;
        for i in 0..SPANS {
            let first = kappa(self.at(i, 0));
            for k in 1..=PER_SPAN {
                worst = worst.max((kappa(self.at(i, k)) - first).abs());
            }
        }
        stated.is_finite().then(|| worst / (stated + noise))
    }

    /// As [`Self::ratio_f64`] at `Interval`: a definite lower bound on
    /// `|Δκ_rel|` over the lower end of the stated drift.
    fn ratio_interval(&self, noise: f64) -> Option<f64> {
        let lift = Interval::from_f64;
        let [s1, s2] = &self.pair;
        let (s1, s2, circle) = (
            s1.fixture_at(geom_core::lift::Stated(&lift)),
            s2.fixture_at(geom_core::lift::Stated(&lift)),
            self.circle.fixture_at(geom_core::lift::Stated(lift)),
        );
        let stated = geom_brep::tangent_span_bounds(
            &s1,
            &s2,
            &circle,
            (lift(self.span.0), lift(self.span.1)),
            geom_brep::CERT_SAMPLES,
            self.band(),
        )
        .unwrap()
        .kappa_drift;
        let kappa = |t: f64| {
            let (p, tau) = circle.ders1(lift(t));
            geom_brep::tangent_jet(&s1, &s2, p, tau).kappa_rel
        };
        let mut worst: f64 = 0.0;
        for i in 0..SPANS {
            let first = kappa(self.at(i, 0));
            for k in 1..=PER_SPAN {
                let d = kappa(self.at(i, k)) - first;
                worst = worst.max(d.lo().max(-d.hi()));
            }
        }
        let bounded = stated.lo().is_finite() && stated.hi().is_finite();
        bounded.then(|| worst / (stated.lo() + noise))
    }
}

const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const O: Point3<f64> = Point3::new(0.0, 0.0, 0.0);

fn plane(at: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(at, normal, normal.orthonormal_basis().0),
    }
}
fn cylinder(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(O, Z, X),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}
fn sphere(centre: Point3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(centre, Z, X),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}
fn torus(big: f64, small: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(O, Z, X),
        ring: geom::RingTorus::fixture(big, small, Tol::witness()),
    }
}
fn cone(half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(O, Z, X),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

const TORI: [(f64, f64); 5] = [(1.0, 0.2), (1.0, 0.25), (0.3, 0.2), (0.21, 0.2), (5.0, 0.1)];

/// A circle on both surfaces of a pair, before any miss.
struct Seat {
    family: &'static str,
    label: String,
    pair: [Surface<f64>; 2],
    centre: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
}

/// The circles that lie on a surface whole.
fn seats() -> Vec<Seat> {
    let mut out = Vec::new();
    for (big, r) in TORI {
        let of = |family, on: &str, pair, centre, axis, radius| Seat {
            family,
            label: format!("torus R {big} r {r}, {on}"),
            pair,
            centre,
            axis,
            radius,
        };
        let ring = torus(big, r);
        let top = Point3::new(0.0, 0.0, r);
        out.push(of(
            "parallel",
            "top plane",
            [plane(top, Z), ring.clone()],
            top,
            Z,
            big,
        ));
        for (side, rho) in [("outer", big + r), ("inner", big - r)] {
            let on = format!("{side} cylinder");
            out.push(of(
                "parallel",
                &on,
                [cylinder(rho), ring.clone()],
                O,
                Z,
                rho,
            ));
        }
        let spine = Point3::new(big, 0.0, 0.0);
        let ball = sphere(spine, r);
        let y = Vec3::new(0.0, 1.0, 0.0);
        out.push(of("meridian", "ball", [ball, ring.clone()], spine, y, r));
        let (sin, cos) = (r / big).asin().sin_cos();
        let tilted = Vec3::new(-sin, 0.0, cos);
        let centre = Point3::new(0.0, r, 0.0);
        // The plane crosses the torus here, so the normals' orientation
        // flips on the way round: the plane, which has no curvature for it
        // to sign, is the second.
        let bitangent = plane(O, tilted);
        out.push(of(
            "villarceau",
            "bitangent plane",
            [ring, bitangent],
            centre,
            tilted,
            big,
        ));
    }
    for degrees in [5.0f64, 30.0, 80.0] {
        let alpha = degrees.to_radians();
        let (sin, cos) = alpha.sin_cos();
        out.push(Seat {
            family: "parallel",
            label: format!("cone {degrees}°, inscribed sphere"),
            pair: [sphere(Point3::new(0.0, 0.0, 1.0), sin), cone(alpha)],
            centre: Point3::new(0.0, 0.0, cos * cos),
            axis: Z,
            radius: sin * cos,
        });
    }
    out
}

/// The misses applied to a seated circle: none, its centre offset by `δ`,
/// its axis tilted by `δ`, and both.
fn misses() -> Vec<(String, Vec3<f64>, Vec3<f64>)> {
    let zero = Vec3::new(0.0, 0.0, 0.0);
    let mut out = vec![("exact".to_owned(), zero, zero)];
    for delta in [1e-2, 1e-3, 1e-7] {
        let shift = Vec3::new(delta, -0.5 * delta, 0.7 * delta);
        let tilt = Vec3::new(delta, 0.3 * delta, -0.4 * delta);
        out.push((format!("offset {delta:e}"), shift, zero));
        out.push((format!("tilt {delta:e}"), zero, tilt));
        out.push((format!("offset+tilt {delta:e}"), shift, tilt));
    }
    out
}

fn seated_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for seat in seats() {
        for (miss, shift, tilt) in misses() {
            let axis = (seat.axis + tilt).normalize();
            let circle = Curve3::circle(
                seat.centre + shift * seat.radius.min(0.2),
                axis,
                geom_core::Size::fixture(seat.radius),
                perp(X, axis).normalize(),
            );
            for span in [(0.0, TAU), (1.0, 1.0 + TAU / 16.0)] {
                rows.push(Row {
                    family: seat.family,
                    label: format!("{}, {miss}, span {span:.2?}", seat.label),
                    pair: seat.pair.clone(),
                    circle: circle.clone(),
                    span,
                });
            }
        }
    }
    rows
}

/// Circles that leave a surface from a point of it along `cos β` of its
/// profile and `sin β` of its parallel, bent as the surface bends there
/// and by `side` within its tangent plane.
fn touching_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    let y = Vec3::new(0.0, 1.0, 0.0);
    let mut seats = Vec::new();
    for (big, r) in TORI {
        for phi in [0.3f64, 1.9, 2.8] {
            let (sin, cos) = phi.sin_cos();
            let p = Point3::new(big + r * cos, 0.0, r * sin);
            let profile = Vec3::new(-sin, 0.0, cos);
            let bends = (1.0 / r, cos / (big + r * cos));
            seats.push((
                format!("torus R {big} r {r} at {phi}"),
                torus(big, r),
                p,
                profile,
                bends,
            ));
        }
    }
    for alpha in [0.1f64, 0.6, 1.3] {
        let (sin, cos) = alpha.sin_cos();
        let p = Point3::new(sin, 0.0, cos);
        let profile = Vec3::new(sin, 0.0, cos);
        seats.push((
            format!("cone {alpha}"),
            cone(alpha),
            p,
            profile,
            (0.0, cos / sin),
        ));
    }
    let p = Point3::new(0.7, 0.0, 0.0);
    seats.push(("cylinder".to_owned(), cylinder(0.7), p, Z, (0.0, 1.0 / 0.7)));
    for (label, surface, p, profile, (bend_phi, bend_theta)) in seats {
        let normal = geom_brep::implicit_gradient(&surface, p).normalize();
        for beta in [0.2f64, 0.8, 1.4] {
            let (sin, cos) = beta.sin_cos();
            let tangent = profile * cos + y * sin;
            let along = bend_phi * cos * cos + bend_theta * sin * sin;
            for side in [0.5, -2.0] {
                let accel = normal * -along + normal.cross(tangent) * side;
                let radius = 1.0 / accel.norm();
                let out = accel.normalize() * -1.0;
                let circle = Curve3::circle(
                    p - out * radius,
                    out.cross(tangent),
                    geom_core::Size::fixture(radius),
                    out,
                );
                for half in [0.02, 0.2] {
                    rows.push(Row {
                        family: "touching",
                        label: format!("{label}, β {beta}, side {side}, ±{half}"),
                        pair: [plane(p, normal), surface.clone()],
                        circle: circle.clone(),
                        span: (-half, half),
                    });
                }
            }
        }
    }
    rows
}

#[test]
fn the_sampled_drift_stays_within_the_stated_bound() {
    let mut worst = std::collections::BTreeMap::<&str, (f64, String)>::new();
    let mut unbounded = std::collections::BTreeMap::<&str, Vec<String>>::new();
    let mut rows = seated_rows();
    rows.extend(touching_rows());
    for row in &rows {
        // Curvatures up to 1/r = 10 round here, an enclosure's more.
        for (ratio, scalar) in [
            (row.ratio_f64(1e-11), "f64"),
            (row.ratio_interval(1e-11), "Interval"),
        ] {
            let Some(ratio) = ratio else {
                let at = format!("{} at {scalar}", row.label);
                unbounded.entry(row.family).or_default().push(at);
                continue;
            };
            let most = worst.entry(row.family).or_default();
            if ratio > most.0 {
                *most = (ratio, format!("{} at {scalar}", row.label));
            }
        }
    }
    println!("unbounded: {unbounded:#?}");
    // Only a circle that lies well off its line, or one bent within a
    // tangent plane, may go near enough to an axis to be left unbounded.
    for (family, rows) in &unbounded {
        let far = |at: &String| at.contains("1e-2") || *family == "touching";
        assert!(rows.iter().all(far), "{family}: {rows:#?}");
    }
    let touching = rows.iter().filter(|row| row.family == "touching").count() * 2;
    assert!(
        unbounded["touching"].len() * 2 < touching,
        "half of the {touching} touching rows are unbounded"
    );
    println!("{} rows; worst sampled/stated: {worst:#?}", rows.len());
    for (family, (ratio, at)) in &worst {
        assert!(
            *ratio <= 1.0,
            "{family}: {ratio:.4} of the stated drift: {at}"
        );
    }
    // The rows' power: where the bound is meant to be near the truth, half
    // of it would not pass.
    for family in ["parallel", "meridian"] {
        assert!(worst[family].0 > 0.5, "{family}: {:?}", worst[family]);
    }
}

/// Where a floor of the argument is at or beside zero, the drift clears no
/// tube, at either scalar: a circle through a cone's apex, a torus whose
/// tube all but fills its ring, and an edge a few zero bands long.
#[test]
fn a_floor_that_reaches_zero_bounds_no_tube() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let circle =
        |center, axis, radius, u| Curve3::circle(center, axis, geom_core::Size::fixture(radius), u);
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let at = |x| Point3::new(x, 0.0, 0.0);
    let bend = || circle(at(1.0), y, 0.25, x);
    let cases = [
        (
            "the apex",
            cone(0.6),
            circle(at(0.3), Z, 0.3, x),
            (0.0, TAU),
        ),
        (
            "a tube that all but fills its ring",
            torus(1.0, 1.0 - 5e-5),
            circle(at(1.0), y, 1.0 - 5e-5, x),
            (0.0, TAU),
        ),
        ("a short edge", torus(1.0, 0.25), bend(), (0.0, 1.2e-8)),
    ];
    let lift = Interval::from_f64;
    let clears = |s: &Surface<f64>, c: &Curve3<f64>, span: (f64, f64)| {
        let other = plane(Point3::origin(), Z);
        let at_f64 =
            geom_brep::tangent_span_bounds(&other, s, c, span, geom_brep::CERT_SAMPLES, band)
                .unwrap()
                .kappa_drift;
        let boxed = geom_brep::tangent_span_bounds(
            &other.fixture_at(geom_core::lift::Stated(&lift)),
            &s.fixture_at(geom_core::lift::Stated(&lift)),
            &c.fixture_at(geom_core::lift::Stated(lift)),
            (lift(span.0), lift(span.1)),
            geom_brep::CERT_SAMPLES,
            band,
        )
        .unwrap()
        .kappa_drift;
        // A curvature of 1e3 is past any of these surfaces'.
        [1e3 - at_f64 > 0.0, (lift(1e3) - boxed).lo() > 0.0]
    };
    for (what, surface, circle, span) in cases {
        assert_eq!(clears(&surface, &circle, span), [false; 2], "{what}");
    }
    assert_eq!(
        clears(&torus(1.0, 0.25), &bend(), (0.0, TAU)),
        [true; 2],
        "the bend's whole circle is bounded"
    );
}
