//! Review probes for PR 10002 (the cone section's image read off each
//! datum once). Random cone sections on and off their cone, at `f64` and
//! at `Interval`: every certificate's envelope is compared with a dense
//! sample of the true miss `|S(P(t)) − C(t)|`, and every refusal's
//! margin with the same sample.
//!
//! The rows print `ROW ...` lines with fixed draws, so the same file run
//! on another tree reads the same poses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::at_apex;
use geom::{Curve3, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::{FocalImage, Pcurve, PcurveCache, PcurveCertifyError, chart_pcurve_over};
use geom_core::{Band, Bounds, Interval, Point3, Real, Vec3};

struct Draw(u64);
impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
            );
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
}

struct Pose {
    surface: Surface<f64>,
    carrier: Curve3<f64>,
    /// The projection's eccentricity, `tan α·tan φ`, unsigned.
    ecc: f64,
}

/// A cone of half-angle `alpha` in a random pose, cut `along` its axis
/// from the apex (negative: the other nappe) by a plane whose normal
/// stands `f·(π/2 − α)` off the axis.
fn pose(draw: &mut Draw, alpha: f64, f: f64, along: f64, band: Band) -> Option<Pose> {
    let axis = draw.dir();
    let seed = draw.dir();
    let u_ref = (seed - axis * seed.dot(axis)).normalize();
    let apex = Point3::new(
        draw.within(-1.0, 1.0),
        draw.within(-1.0, 1.0),
        draw.within(-1.0, 1.0),
    );
    let surface = Surface::Cone {
        frame: geom::Frame::new(apex, axis, u_ref),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let side_seed = draw.dir();
    let side = axis.cross(side_seed).normalize();
    let phi = f * (core::f64::consts::FRAC_PI_2 - alpha);
    let normal = (axis * phi.cos() + side * phi.sin()).normalize();
    let plane = Surface::Plane {
        frame: geom::Frame::new(apex + axis * along, normal, side.cross(normal).normalize()),
    };
    let reach = 4.0 * along.abs() / (1.0 - f.abs()).max(1e-3) * (1.0 + alpha.tan());
    match plane_cone_section(&plane, &surface, &at_apex(&surface, reach), band) {
        Ok(PlaneConeSection::TiltedEllipse(carrier)) => Some(Pose {
            surface,
            carrier,
            ecc: alpha.tan() * phi.tan(),
        }),
        _ => None,
    }
}

fn sampled(image: &Pcurve<f64>, c: &Curve3<f64>, s: &Surface<f64>, (t0, t1): (f64, f64)) -> f64 {
    (0..=2048)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / 2048.0;
            let uv = image.eval(t);
            s.eval(uv.x, uv.y).distance(c.eval(t))
        })
        .fold(0.0, f64::max)
}

fn size(c: &Curve3<f64>, s: &Surface<f64>) -> f64 {
    let (Curve3::Ellipse(e), Surface::Cone { frame, .. }) = (c, s) else {
        unreachable!()
    };
    e.semi_axes_by_size()
        .0
        .max(e.frame().origin().distance(Point3::origin()))
        .max(frame.origin().distance(Point3::origin()))
}

fn margin_of(e: &PcurveCertifyError) -> Option<f64> {
    match e {
        PcurveCertifyError::Escalated { cause, .. } => {
            Some(geom_core::test_support::upper(cause.margin))
        }
        _ => None,
    }
}

fn kind(e: &PcurveCertifyError) -> String {
    let s = format!("{e:?}");
    s.chars().take(60).collect::<String>().replace('\n', " ")
}

/// What one door answered for one pose at one scalar.
enum Got {
    NoImage(String),
    Refused {
        why: String,
        margin: Option<f64>,
        sup: f64,
    },
    Certified {
        envelope: f64,
        sup: f64,
    },
}

fn at_f64(c: &Curve3<f64>, s: &Surface<f64>, span: (f64, f64), band: Band) -> (Got, Option<f64>) {
    let image = match chart_pcurve_over(c, span.0, span.1, s, band) {
        Ok(image) => image,
        Err(e) => return (Got::NoImage(kind(&e)), None),
    };
    let beta = match image {
        Pcurve::FocalSection(FocalImage { beta, .. }) => Some(beta),
        _ => None,
    };
    let sup = sampled(&image, c, s, span);
    let got = match PcurveCache::certify(image, span.0, span.1, c, s, band) {
        Ok(cache) => Got::Certified {
            envelope: cache.certificate().envelope,
            sup,
        },
        Err(e) => Got::Refused {
            why: kind(&e),
            margin: margin_of(&e),
            sup,
        },
    };
    (got, beta)
}

/// The same pose lifted to `Interval` as stored data is (its frames by
/// their polar enclosures), derived and certified there; the sample is
/// the `f64` image's.
fn at_interval(c: &Curve3<f64>, s: &Surface<f64>, span: (f64, f64), band: Band) -> Got {
    let f = <Interval as Real>::from_f64;
    let (ci, si) = (
        c.fixture_at(geom_core::lift::Stated(f)),
        s.fixture_at(geom_core::lift::Stated(&f)),
    );
    let image = match chart_pcurve_over(&ci, f(span.0), f(span.1), &si, band) {
        Ok(image) => image,
        Err(e) => return Got::NoImage(kind(&e)),
    };
    // The truth sampled is the interval image's midpoint image, at f64.
    let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
    let sup = match &image {
        Pcurve::FocalSection(_) => {
            let at = image.fixture_at(geom_core::lift::Stated(mid));
            sampled(&at, c, s, span)
        }
        _ => f64::NAN,
    };
    match PcurveCache::certify(image, f(span.0), f(span.1), &ci, &si, band) {
        Ok(cache) => Got::Certified {
            envelope: cache.certificate().envelope.hi(),
            sup,
        },
        Err(e) => Got::Refused {
            why: kind(&e),
            margin: margin_of(&e),
            sup,
        },
    }
}

const ALPHAS: [f64; 8] = [0.01, 0.1, 0.3, 0.45, 0.8, 1.2, 1.5, 1.565];
const TILTS: [f64; 9] = [-0.9999, -0.99, -0.7, -0.2, 1e-9, 0.3, 0.8, 0.999, 0.999_99];

fn bands() -> [Band; 2] {
    [
        Band::new(1e-9, 1e-8).unwrap(),
        Band::new(1e-12, 1e-11).unwrap(),
    ]
}

/// On a section: every certificate's envelope covers the sampled miss, at
/// both scalars, both nappes, every tilt sign; and the stored `β` against
/// the section's own `e = tan α·tan φ`.
#[test]
fn review_on_a_section_the_envelope_covers_the_sampled_miss() {
    let mut draw = Draw(0x5eed_1000_2000_0001);
    let mut under = Vec::new();
    let (mut asked, mut certified, mut certified_i) = (0, 0, 0);
    for band in bands() {
        for alpha in ALPHAS {
            for f in TILTS {
                for along in [1.3, -0.7] {
                    let Some(p) = pose(&mut draw, alpha, f, along, band) else {
                        println!(
                            "ROW on band {:e} a {alpha} f {f} h {along}: no section",
                            band.zero()
                        );
                        continue;
                    };
                    let scale = size(&p.carrier, &p.surface);
                    for span in [(0.0, core::f64::consts::TAU), (0.4, 1.1), (-2.5, 3.0)] {
                        asked += 1;
                        let what = format!(
                            "band {:e} a {alpha} f {f} h {along} span {span:?}",
                            band.zero()
                        );
                        let (got, beta) = at_f64(&p.carrier, &p.surface, span, band);
                        let e_of = |b: f64| 2.0 * b / (1.0 + b * b);
                        let de = beta.map_or(f64::NAN, |b| (e_of(b).abs() - p.ecc.abs()).abs());
                        let k2 = 1.0 - p.ecc * p.ecc;
                        match got {
                            Got::Certified { envelope, sup } => {
                                certified += 1;
                                println!(
                                    "ROW on f64 {what}: env {envelope:.3e} sup {sup:.3e} env/u·size {:.1} de {de:.2e} k2 {k2:.2e}",
                                    envelope / (f64::EPSILON * 0.5 * scale)
                                );
                                if envelope < sup {
                                    under.push(format!(
                                        "f64 {what}: env {envelope:e} < sup {sup:e}"
                                    ));
                                }
                            }
                            Got::Refused { why, margin, sup } => println!(
                                "ROW on f64 {what}: REFUSED {why} margin {margin:?} sup {sup:.3e} de {de:.2e} k2 {k2:.2e}"
                            ),
                            Got::NoImage(why) => println!("ROW on f64 {what}: NOIMAGE {why}"),
                        }
                        match at_interval(&p.carrier, &p.surface, span, band) {
                            Got::Certified { envelope, sup } => {
                                certified_i += 1;
                                println!(
                                    "ROW on Interval {what}: env {envelope:.3e} sup {sup:.3e}"
                                );
                                if envelope < sup {
                                    under.push(format!(
                                        "Interval {what}: env {envelope:e} < sup {sup:e}"
                                    ));
                                }
                            }
                            Got::Refused { why, margin, sup } => println!(
                                "ROW on Interval {what}: REFUSED {why} margin {margin:?} sup {sup:.3e}"
                            ),
                            Got::NoImage(why) => println!("ROW on Interval {what}: NOIMAGE {why}"),
                        }
                    }
                }
            }
        }
    }
    println!("ROW on TOTAL asked {asked} certified f64 {certified} Interval {certified_i}");
    assert!(certified > asked / 4, "the probe certifies a fair share");
    assert!(under.is_empty(), "{under:#?}");
}

/// `e` moved off its cone in one of seven ways by `d`.
fn moved(p: &Pose, how: usize, d: f64, draw: &mut Draw) -> (Curve3<f64>, Surface<f64>) {
    let Curve3::Ellipse(e) = p.carrier else {
        unreachable!()
    };
    let (c, n, u) = (e.frame().origin(), e.frame().axis(), e.frame().u_ref());
    let v = n.cross(u);
    let (a, b) = (e.semi_u(), e.semi_v());
    let ellipse = |c: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, n, u),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    let Surface::Cone { frame, half_angle } = p.surface else {
        unreachable!()
    };
    let turn = |x: Vec3<f64>, about: Vec3<f64>, by: f64| {
        x * by.cos() + about.cross(x) * by.sin() + about * (about.dot(x) * (1.0 - by.cos()))
    };
    match how {
        // Along the carrier's own first axis: the focus reading moves, the rise does not.
        0 => (ellipse(c + u * d, n, u, a, b), p.surface.clone()),
        1 => (ellipse(c + v * d, n, u, a, b), p.surface.clone()),
        2 => (ellipse(c + draw.dir() * d, n, u, a, b), p.surface.clone()),
        // Tilted about its second axis: the rise reading moves.
        3 => (
            ellipse(c, turn(n, v, d), turn(u, v, d), a, b),
            p.surface.clone(),
        ),
        4 => (ellipse(c, turn(n, u, d), u, a, b), p.surface.clone()),
        // Spun in its own plane.
        5 => (ellipse(c, n, turn(u, n, d), a, b), p.surface.clone()),
        6 => (ellipse(c, n, u, a, b * (1.0 + d)), p.surface.clone()),
        7 => (ellipse(c, n, u, a * (1.0 + d), b), p.surface.clone()),
        8 => (
            ellipse(c, n, u, a * (1.0 + d), b * (1.0 + d)),
            p.surface.clone(),
        ),
        _ => (
            p.carrier.clone(),
            Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(half_angle.get() + d),
            },
        ),
    }
}

/// Off a section: no certificate is under the sampled miss, at either
/// scalar; and a refusal's margin is of the size of the sampled miss.
#[test]
fn review_off_a_section_nothing_certifies_under_its_sampled_miss() {
    let mut draw = Draw(0x5eed_1000_2000_0002);
    let mut under = Vec::new();
    let mut loose = Vec::new();
    let (mut asked, mut refused, mut certified, mut noimage) = (0, 0, 0, 0);
    // margin over sup, of the refusals that carry a margin
    let mut ratios: Vec<f64> = Vec::new();
    for band in bands() {
        for alpha in [0.02, 0.3, 0.8, 1.4, 1.56] {
            for f in [-0.99, -0.5, 0.01, 0.6, 0.999] {
                let along = if draw.unit() < 0.5 { 1.1 } else { -0.9 };
                let Some(p) = pose(&mut draw, alpha, f, along, band) else {
                    continue;
                };
                for how in 0..10 {
                    for d in [1e-14, 1e-12, 3e-11, 1e-9, 3e-8, 1e-6, 1e-4, 1e-2] {
                        let (c, s) = moved(&p, how, d, &mut draw);
                        for span in [(0.0, core::f64::consts::TAU), (0.4, 1.1)] {
                            let what = format!(
                                "band {:e} a {alpha} f {f} h {along} how {how} d {d:e} span {span:?}",
                                band.zero()
                            );
                            for (scalar, got) in [
                                ("f64", at_f64(&c, &s, span, band).0),
                                ("Interval", at_interval(&c, &s, span, band)),
                            ] {
                                asked += 1;
                                match got {
                                    Got::Certified { envelope, sup } => {
                                        certified += 1;
                                        if envelope < sup {
                                            under.push(format!(
                                                "{scalar} {what}: env {envelope:e} < sup {sup:e}"
                                            ));
                                        }
                                        if sup > band.zero() {
                                            under.push(format!(
                                                "{scalar} {what}: certified, sup {sup:e} past the band"
                                            ));
                                        }
                                    }
                                    Got::Refused { why, margin, sup } => {
                                        refused += 1;
                                        if let Some(m) = margin
                                            && sup > 100.0 * f64::EPSILON * size(&c, &s)
                                        {
                                            ratios.push(m / sup);
                                            if (why.contains("check: Envelope") && m < sup)
                                                || m > 50.0 * sup + 10.0 * band.zero()
                                            {
                                                loose.push(format!(
                                                    "{scalar} {what}: {why} margin {m:e} sup {sup:e}"
                                                ));
                                            }
                                        }
                                    }
                                    Got::NoImage(_) => noimage += 1,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    ratios.sort_by(f64::total_cmp);
    let q = |x: f64| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let i = ((ratios.len() - 1) as f64 * x) as usize;
        ratios[i]
    };
    println!(
        "ROW off TOTAL asked {asked} certified {certified} refused {refused} noimage {noimage}; \
         margin/sup over {} refusals: min {:.3} q10 {:.3} median {:.3} q90 {:.3} max {:.3}",
        ratios.len(),
        q(0.0),
        q(0.1),
        q(0.5),
        q(0.9),
        q(1.0)
    );
    for l in &loose {
        println!("ROW off LOOSE {l}");
    }
    assert!(under.is_empty(), "{under:#?}");
}

/// Whether an enclosure frame can hold a rotation: each axis's squared
/// length can be 1 and each pair's dot product 0 over the box, every
/// range read exactly off the brackets' ends (`geom`'s own
/// `can_hold_a_rotation`, which is private to its tests). A necessary
/// condition.
fn can_hold_a_rotation(f: &geom::Frame<Interval>) -> bool {
    use geom_core::exact::Expansion;
    let ends = |x: Interval| (x.lo(), x.hi());
    let value = |e: &Expansion| e.components().iter().sum::<f64>();
    let range = |x: (f64, f64), y: (f64, f64)| {
        let mut cands = [
            Expansion::product(x.0, y.0),
            Expansion::product(x.0, y.1),
            Expansion::product(x.1, y.0),
            Expansion::product(x.1, y.1),
        ];
        cands.sort_by(|a, b| value(a).total_cmp(&value(b)));
        let [lo, _, _, hi] = cands;
        (lo, hi)
    };
    let square = |x: (f64, f64)| {
        let (lo, hi) = range(x, x);
        if x.0 <= 0.0 && x.1 >= 0.0 {
            (Expansion::product(0.0, 0.0), hi)
        } else {
            (lo, hi)
        }
    };
    let spans = |terms: [(Expansion, Expansion); 3], target: f64| {
        let (mut lo, mut hi) = (
            Expansion::product(-target, 1.0),
            Expansion::product(-target, 1.0),
        );
        for (l, h) in terms {
            lo.add_expansion(&l);
            hi.add_expansion(&h);
        }
        value(&lo) <= 0.0 && value(&hi) >= 0.0
    };
    let axes = [f.axis(), f.u_ref(), f.v_ref()];
    let col = |v: Vec3<Interval>| [ends(v.x), ends(v.y), ends(v.z)];
    let unit = axes.iter().all(|&v| {
        let c = col(v);
        spans([square(c[0]), square(c[1]), square(c[2])], 1.0)
    });
    let square_pairs = [(0, 1), (0, 2), (1, 2)].iter().all(|&(i, j)| {
        let (a, b) = (col(axes[i]), col(axes[j]));
        spans(
            [range(a[0], b[0]), range(a[1], b[1]), range(a[2], b[2])],
            0.0,
        )
    });
    unit && square_pairs
}

fn widest(f: &geom::Frame<Interval>) -> f64 {
    [f.axis(), f.u_ref(), f.v_ref()]
        .iter()
        .flat_map(|v| [v.x, v.y, v.z])
        .map(|x| x.hi() - x.lo())
        .fold(0.0, f64::max)
}

/// The frames a mirror and a placement hand the chart door at `Interval`
/// can hold a rotation: a stored `f64` frame read by its polar enclosure,
/// its image under the mirror map built at `Interval` from stated
/// normals (the split cone's `(3/7, −6/7, 2/7)` among them), under a
/// rigid motion lifted the same way, and under both in either order.
#[test]
fn review_a_mirrored_or_placed_enclosure_frame_can_hold_a_rotation() {
    let f = <Interval as Real>::from_f64;
    let mut draw = Draw(0x5eed_1000_2000_0003);
    let tol = geom_core::Tol::witness();
    let mut bad = Vec::new();
    let mut widths = [0.0_f64; 4];
    for i in 0..2000 {
        let axis = draw.dir();
        let seed = draw.dir();
        let stored = geom::Frame::new(
            Point3::new(
                draw.within(-3.0, 3.0),
                draw.within(-3.0, 3.0),
                draw.within(-3.0, 3.0),
            ),
            axis,
            (seed - axis * seed.dot(axis)).normalize(),
        );
        let read = stored.fixture_at(f);
        let normal = if i == 0 {
            Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0)
        } else {
            draw.dir() * draw.within(0.2, 5.0)
        };
        let at = Point3::new(0.2, 0.1, -0.3);
        let mirror =
            geom_core::linalg::frame::mirror_across_plane(at.map(f), normal.map(f), tol).unwrap();
        let turn = geom_core::RigidMotion::rotation_about_axis(
            Point3::new(
                draw.within(-1.0, 1.0),
                draw.within(-1.0, 1.0),
                draw.within(-1.0, 1.0),
            ),
            geom_core::UnitVec3::checked(draw.dir()),
            draw.within(-3.0, 3.0),
        )
        .unwrap()
        .fixture_at(f);
        let cases = [
            ("polar read", read),
            ("mirrored W", read.reflected(&mirror, geom_core::Negated::W)),
            ("mirrored V", read.reflected(&mirror, geom_core::Negated::V)),
            ("placed", read.moved(&turn)),
            (
                "placed then mirrored",
                read.moved(&turn).reflected(&mirror, geom_core::Negated::V),
            ),
            (
                "mirrored then placed",
                read.reflected(&mirror, geom_core::Negated::V).moved(&turn),
            ),
            (
                "mirrored twice",
                read.reflected(&mirror, geom_core::Negated::V)
                    .reflected(&mirror, geom_core::Negated::V),
            ),
        ];
        for (k, (name, frame)) in cases.iter().enumerate() {
            if !can_hold_a_rotation(frame) {
                bad.push(format!("draw {i}, {name}: {frame:?}"));
            }
            let slot = match k {
                0 => 0,
                1 | 2 => 1,
                3 => 2,
                _ => 3,
            };
            widths[slot] = widths[slot].max(widest(frame));
        }
    }
    println!(
        "ROW frames widest entry: polar read {:.2e}, mirrored {:.2e}, placed {:.2e}, both {:.2e}",
        widths[0], widths[1], widths[2], widths[3]
    );
    assert!(
        bad.is_empty(),
        "{} hold no rotation; first: {}",
        bad.len(),
        bad[0]
    );
}
