//! Review probe (lane r1): dumps the walk's brackets on fixtures, at
//! `f64`, `Interval` and `Dual64`, for an oracle outside the crate
//! (`review-probes/composite-r1/oracle.py`) to hold against the exact
//! root. The one row here that asserts is the dual's bit-for-bit pin.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Dual64, Interval, Point3, Vec3};

use crate::curve_face::{Each, Held};
use crate::curve_pair::Span;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    // `R1_ZERO` re-runs the dump at another row of the band.
    let zero = std::env::var("R1_ZERO")
        .ok()
        .and_then(|z| z.parse().ok())
        .unwrap_or(ZERO);
    Band::new(zero, 10.0 * zero).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

pub(super) struct Fx {
    pub label: String,
    pub surface: Surface<f64>,
    pub degree: usize,
    pub knots: Vec<f64>,
    pub control: Vec<Point3<f64>>,
    pub weights: Vec<f64>,
    pub span: (f64, f64),
    /// Half-width laid on every control `z` at `Interval` (0: points).
    pub fat: f64,
}

impl Fx {
    pub fn net(&self) -> NurbsCurve3<f64> {
        NurbsCurve3::new(
            KnotVector::clamped(self.knots.clone(), self.degree).unwrap(),
            self.control.clone(),
            self.weights.clone(),
        )
        .unwrap()
    }
}

fn bezier_knots(degree: usize) -> Vec<f64> {
    let mut k = vec![0.0; degree + 1];
    k.extend(vec![1.0; degree + 1]);
    k
}

fn segment_ctrl(degree: usize, a: Point3<f64>, b: Point3<f64>) -> Vec<Point3<f64>> {
    #[allow(clippy::cast_precision_loss)]
    (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect()
}

fn seg(label: &str, surface: Surface<f64>, degree: usize, a: Point3<f64>, b: Point3<f64>) -> Fx {
    Fx {
        label: label.to_owned(),
        surface,
        degree,
        knots: bezier_knots(degree),
        control: segment_ctrl(degree, a, b),
        weights: vec![1.0; degree + 1],
        span: (0.0, 1.0),
        fat: 0.0,
    }
}

fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A surface of `kind` through `p` with outward normal `n` there.
fn through(kind: &str, p: Point3<f64>, n: Vec3<f64>, size: (f64, f64)) -> Surface<f64> {
    let n = unit(n);
    let helper = if n.z.abs() < 0.9 {
        Vec3::unit_z()
    } else {
        Vec3::unit_x()
    };
    let a = unit(n.cross(helper));
    match kind {
        "plane" => Surface::Plane {
            frame: geom::Frame::new(p, n, a),
        },
        "cylinder" => Surface::Cylinder {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, geom_core::Tol::witness()),
        },
        "sphere" => Surface::Sphere {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, geom_core::Tol::witness()),
        },
        "torus" => Surface::Torus {
            frame: geom::Frame::new(p - n * (size.0 + size.1), a, n),
            ring: geom::RingTorus::fixture(size.0, size.1, geom_core::Tol::witness()),
        },
        _ => panic!("kind"),
    }
}

/// The PR's eleven, rebuilt from its recipe.
fn the_prs() -> Vec<Fx> {
    let mut out = Vec::new();
    for sin in [1e-2, 1e-3, 0.7] {
        let t_star = 0.3;
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        out.push(seg(
            &format!("pr plane sin={sin}"),
            ground(),
            3,
            Point3::origin() - d * t_star,
            Point3::origin() + d * (1.0 - t_star),
        ));
    }
    for (major, minor, sin) in [
        (100.0, 0.1, 1e-3),
        (100.0, 0.1, 1e-2),
        (100.0, 0.01, 1e-2),
        (10.0, 0.01, 1e-2),
        (2.0, 0.5, 1e-2),
        (2.0, 0.5, 0.7),
    ] {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let ring = Surface::Torus {
            frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * (major + minor) * sin.min(0.1);
        out.push(seg(
            &format!("pr torus {major}x{minor} sin={sin}"),
            ring,
            3,
            q - d * (0.37 * len),
            q + d * (0.63 * len),
        ));
    }
    for sin in [1e-2, 1e-3] {
        let radius = 1000.0;
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-radius, 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let d = unit(Vec3::new(sin, (1.0f64 - sin * sin).sqrt(), 0.0));
        let len = 0.5 * radius * sin;
        out.push(seg(
            &format!("pr cylinder 1km sin={sin}"),
            wall,
            3,
            Point3::origin() - d * (0.37 * len),
            Point3::origin() + d * (0.63 * len),
        ));
    }
    out
}

/// A straight carrier through `q` at the share `t_star`, of length `len`,
/// meeting a surface of `kind` there at the sine `sin`.
#[allow(clippy::too_many_arguments)]
fn straight(
    label: &str,
    kind: &str,
    size: (f64, f64),
    sin: f64,
    degree: usize,
    len: f64,
    t_star: f64,
) -> Fx {
    let q = Point3::new(0.13, -0.27, 0.41);
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    seg(
        label,
        through(kind, q, n, size),
        degree,
        q - d * (t_star * len),
        q + d * ((1.0 - t_star) * len),
    )
}

/// A cubic B-spline with one interior knot at 1/2 (C2 there... C1 at
/// least), its speed unequal on the two pieces, whose height over the
/// ground is `slope·(t − 1/2 − delta)` exactly in real arithmetic.
fn knotted(label: &str, slope: f64, delta: f64, scale: f64) -> Fx {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let greville = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0];
    let xs = [0.0, 0.1, 0.5, 2.0, 6.0];
    let ys = [0.0, 0.3, -0.2, 0.4, 0.0];
    let control = (0..5)
        .map(|i| {
            Point3::new(
                xs[i] * scale,
                ys[i] * scale,
                slope * (greville[i] - 0.5 - delta),
            )
        })
        .collect();
    Fx {
        label: label.to_owned(),
        surface: ground(),
        degree: 3,
        knots,
        control,
        weights: vec![1.0; 5],
        span: (0.0, 1.0),
        fat: 0.0,
    }
}

/// The same knotted carrier against a curved surface through its point
/// at `1/2 + delta`.
fn knotted_on(label: &str, kind: &str, size: (f64, f64), sin: f64, delta: f64) -> Fx {
    let mut fx = knotted(label, 0.3, 0.0, 1.0);
    let net = fx.net();
    let t = 0.5 + delta;
    let p = net.eval(t);
    let h = 1e-6;
    let d = unit(net.eval(t + h) - net.eval(t - h));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    fx.surface = through(kind, p, n, size);
    fx
}

/// A curved cubic Bézier against a surface through its point at `t_star`.
fn curved(label: &str, kind: &str, size: (f64, f64), sin: f64, t_star: f64, scale: f64) -> Fx {
    let control: Vec<Point3<f64>> = [
        (0.0, 0.0, 0.0),
        (1.0, 2.0, 0.5),
        (3.0, -1.0, 1.5),
        (4.0, 1.0, 0.2),
    ]
    .iter()
    .map(|&(x, y, z)| Point3::new(x * scale, y * scale, z * scale))
    .collect();
    let mut fx = Fx {
        label: label.to_owned(),
        surface: ground(),
        degree: 3,
        knots: bezier_knots(3),
        control,
        weights: vec![1.0, 0.7, 1.3, 1.0],
        span: (0.0, 1.0),
        fat: 0.0,
    };
    let net = fx.net();
    let p = net.eval(t_star);
    let h = 1e-6;
    let d = unit(net.eval(t_star + h) - net.eval(t_star - h));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    fx.surface = through(kind, p, n, size);
    fx
}

pub(super) fn mine() -> Vec<Fx> {
    let mut out = Vec::new();
    // Steep crossings.
    for (kind, size) in [
        ("plane", (0.0, 0.0)),
        ("cylinder", (1000.0, 0.0)),
        ("cylinder", (0.25, 0.0)),
        ("sphere", (50.0, 0.0)),
        ("torus", (100.0, 0.1)),
        ("torus", (100.0, 0.01)),
        ("torus", (2.0, 0.5)),
    ] {
        for sin in [1.0, 0.999, 0.3] {
            // Short enough that the line leaves a thin tube once.
            let len = if kind == "torus" { size.1 * 0.8 } else { 0.2 };
            out.push(straight(
                &format!("steep {kind} {size:?} sin={sin}"),
                kind,
                size,
                sin,
                3,
                len,
                0.3,
            ));
        }
    }
    // Shallow on kinds the PR does not name.
    for (kind, size, sin, len) in [
        ("sphere", (1000.0, 0.0), 1e-3, 0.5),
        ("sphere", (1000.0, 0.0), 1e-2, 5.0),
        ("cylinder", (1.0e4, 0.0), 1e-3, 5.0),
        ("torus", (1000.0, 0.01), 1e-2, 5e-5),
        ("torus", (1000.0, 1.0), 1e-3, 5e-4),
        ("torus", (50.0, 5.0), 1e-3, 2.5e-3),
    ] {
        out.push(straight(
            &format!("shallow {kind} {size:?} sin={sin}"),
            kind,
            size,
            sin,
            3,
            len,
            0.37,
        ));
    }
    // In the session box (1 km), at sines below the PR's.
    for (kind, size) in [
        ("cylinder", (1000.0, 0.0)),
        ("sphere", (1000.0, 0.0)),
        ("torus", (100.0, 0.1)),
        ("torus", (900.0, 50.0)),
        ("plane", (0.0, 0.0)),
    ] {
        for sin in [1e-4, 1e-5, 1e-6] {
            let reach: f64 = if kind == "torus" {
                size.1
            } else {
                f64::max(size.0, 1.0)
            };
            out.push(straight(
                &format!("inbox shallow {kind} {size:?} sin={sin}"),
                kind,
                size,
                sin,
                3,
                0.5 * reach * sin,
                0.37,
            ));
        }
    }
    // Degrees other than cubic.
    for degree in [1, 2, 4, 5, 6, 7, 9] {
        for (kind, size) in [
            ("plane", (0.0, 0.0)),
            ("cylinder", (10.0, 0.0)),
            ("torus", (2.0, 0.5)),
        ] {
            out.push(straight(
                &format!("degree {degree} {kind}"),
                kind,
                size,
                0.05,
                degree,
                0.1,
                0.37,
            ));
        }
    }
    // A crossing near parameter zero, far from the span's end in metres.
    for t_star in [1e-3, 1e-4, 1e-5, 1e-7] {
        out.push(straight(
            &format!("near-zero-parameter plane t*={t_star}"),
            "plane",
            (0.0, 0.0),
            0.5,
            3,
            1000.0,
            t_star,
        ));
    }
    // A knot: on it, and within and past the band of it.
    for slope in [0.3, 3e-3] {
        for delta_m in [0.0, 1e-3, 0.3, 0.9, 3.0, 30.0, -0.3, -3.0, -30.0] {
            // Metres along the carrier per unit parameter at the knot is
            // about 2.4; `delta_m` is in zero bands along the carrier.
            let delta = delta_m * ZERO / 2.4;
            out.push(knotted(
                &format!("knot plane slope={slope} delta={delta_m}z"),
                slope,
                delta,
                1.0,
            ));
        }
    }
    for (kind, size) in [("cylinder", (1000.0, 0.0)), ("torus", (100.0, 0.1))] {
        for sin in [0.3, 1e-2] {
            for delta_m in [0.0, 0.3, 3.0, -0.3, -3.0] {
                out.push(knotted_on(
                    &format!("knot {kind} sin={sin} delta={delta_m}z"),
                    kind,
                    size,
                    sin,
                    delta_m * ZERO / 2.4,
                ));
            }
        }
    }
    // Curved, rational carriers.
    for (kind, size, sin) in [
        ("plane", (0.0, 0.0), 1e-2),
        ("plane", (0.0, 0.0), 0.8),
        ("cylinder", (1000.0, 0.0), 1e-2),
        ("cylinder", (1000.0, 0.0), 0.8),
        ("torus", (100.0, 0.1), 0.8),
        ("sphere", (500.0, 0.0), 1e-2),
    ] {
        // On a thin tube the curve is scaled down to leave it once.
        let scale = if kind == "torus" { 0.01 } else { 1.0 };
        out.push(curved(
            &format!("curved rational {kind} sin={sin}"),
            kind,
            size,
            sin,
            0.41,
            scale,
        ));
    }
    // The span's near end within the band of the crossing, both sides.
    for (name, base) in [
        (
            "plane",
            straight("x", "plane", (0.0, 0.0), 1e-2, 3, 1.0, 0.37),
        ),
        (
            "cylinder",
            straight("x", "cylinder", (1000.0, 0.0), 1e-3, 3, 0.5, 0.37),
        ),
        (
            "torus",
            straight("x", "torus", (100.0, 0.1), 1e-2, 3, 0.05, 0.37),
        ),
    ] {
        let len = (base.control[3] - base.control[0]).norm();
        for bands in [
            0.0, 1e-6, 1e-3, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, -1e-6, -1e-3, -0.3, -0.9, -1.1,
            -3.0, -9.0, -11.0, -30.0,
        ] {
            // The span starts `bands` zero bands before the crossing
            // (negative: after it, so the crossing is off the span).
            let t0 = 0.37 - bands * ZERO / len;
            out.push(Fx {
                label: format!("near-start {name} {bands}z"),
                span: (t0, 1.0),
                ..seg(
                    "x",
                    base.surface.clone(),
                    3,
                    base.control[0],
                    base.control[3],
                )
            });
            let t1 = 0.37 + bands * ZERO / len;
            out.push(Fx {
                label: format!("near-stop {name} {bands}z"),
                span: (0.0, t1),
                ..seg(
                    "x",
                    base.surface.clone(),
                    3,
                    base.control[0],
                    base.control[3],
                )
            });
        }
        // Float steps about the crossing: the end's residual and the
        // form part by rounding here.
        let mut t = 0.37f64;
        for _ in 0..40 {
            t = t.next_down();
        }
        for k in 0..80 {
            if k % 2 == 0 {
                out.push(Fx {
                    label: format!("ulp-start {name} {}", k - 40),
                    span: (t, 1.0),
                    ..seg(
                        "x",
                        base.surface.clone(),
                        3,
                        base.control[0],
                        base.control[3],
                    )
                });
                out.push(Fx {
                    label: format!("ulp-stop {name} {}", k - 40),
                    span: (0.0, t),
                    ..seg(
                        "x",
                        base.surface.clone(),
                        3,
                        base.control[0],
                        base.control[3],
                    )
                });
            }
            t = t.next_up();
        }
    }
    // Fat data at Interval: the members' roots spread, and the halving
    // cannot prove a side between them.
    for (fat, sin) in [(1e-12, 1e-2), (1e-10, 1e-2), (1e-10, 0.7), (3e-9, 0.7)] {
        let t_star = 0.3;
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        out.push(Fx {
            fat,
            ..seg(
                &format!("fat plane w={fat} sin={sin}"),
                ground(),
                3,
                Point3::origin() - d * t_star,
                Point3::origin() + d * (1.0 - t_star),
            )
        });
    }
    out
}

fn surface_line(s: &Surface<f64>) -> String {
    let v = |v: Vec3<f64>| format!("{:?},{:?},{:?}", v.x, v.y, v.z);
    let p = |p: Point3<f64>| format!("{:?},{:?},{:?}", p.x, p.y, p.z);
    match s {
        Surface::Plane { frame } => format!("plane;{};{};0;0", p(frame.origin()), v(frame.axis())),
        Surface::Cylinder { frame, radius, .. } => format!(
            "cylinder;{};{};{:?};0",
            p(frame.origin()),
            v(frame.axis()),
            radius.get()
        ),
        Surface::Sphere { frame, radius, .. } => format!(
            "sphere;{};{};{:?};0",
            p(frame.origin()),
            v(frame.axis()),
            radius.get()
        ),
        Surface::Torus { frame, .. } => {
            let (major, minor) = s.revolved_radii();
            format!(
                "torus;{};{};{:?};{:?}",
                p(frame.origin()),
                v(frame.axis()),
                major,
                minor
            )
        }
        _ => panic!("surface"),
    }
}

fn fx_line(fx: &Fx) -> String {
    let join = |xs: &[f64]| {
        xs.iter()
            .map(|x| format!("{x:?}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let ctrl: Vec<f64> = fx.control.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    format!(
        "FX|{}|{}|{}|{}|{}|{}|{:?},{:?}|{:?}",
        fx.label,
        surface_line(&fx.surface),
        fx.degree,
        join(&fx.knots),
        join(&ctrl),
        join(&fx.weights),
        fx.span.0,
        fx.span.1,
        fx.fat
    )
}

/// One scalar's run: the walk's roots with their brackets, and through
/// `cross` and the storing door.
fn run<T: crate::ScalarLanes + crate::curve_face::StoresCrossing>(
    fx: &Fx,
    scalar: &str,
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    span: (T, T),
    b: &dyn Fn(T) -> (f64, f64),
) -> Vec<[f64; 4]> {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let span = Span::new(&carrier, span);
    let walked = super::method(&span, surface, band());
    let mut brackets = Vec::new();
    let mut line = format!("RUN|{}|{scalar}|", fx.label);
    for (t, held) in walked.roots.iter().zip(&walked.held) {
        let Held::Composite(bracket) = held else {
            panic!("composite");
        };
        let (lo, hi) = bracket.ends();
        let (t, lo, hi, len) = (b(*t), b(lo), b(hi), b(bracket.length()));
        brackets.push([lo.0, lo.1, hi.0, hi.1]);
        line += &format!(
            "root:{:?},{:?},{:?},{:?},{:?},{:?},{},{:?};",
            t.0,
            t.1,
            lo.0,
            lo.1,
            hi.0,
            hi.1,
            bracket.crosses(),
            len.1
        );
    }
    line += "|";
    for ((lo, hi), fault) in &walked.windows {
        line += &format!(
            "window:{:?},{:?},{};",
            b(*lo).0,
            b(*hi).1,
            format!("{fault:?}").replace(['|', ';', '\n'], " ")
        );
    }
    println!("{line}");
    let mut line = format!("CROSS|{}|{scalar}|", fx.label);
    match crate::curve_face::cross(&span, surface, band()) {
        Ok(found) => {
            for m in &found.meetings {
                let each = match m.place.decide_each(|_| true) {
                    Each::One(_) => "one".to_owned(),
                    Each::Every(v) => format!("every{}", v.len()),
                    Each::Stretch => "stretch".to_owned(),
                };
                let stored = match m.place.stored(&span, surface, band()) {
                    Ok(s) => {
                        let (t, _, candidates) = s.into_parts();
                        let t = b(t);
                        format!(
                            "stored:{:?},{:?},{}",
                            t.0,
                            t.1,
                            format!("{candidates:?}").replace(['|', ';', '\n'], " ")
                        )
                    }
                    Err(e) => format!(
                        "refused:{}",
                        format!("{e:?}").replace(['|', ';', '\n'], " ")
                    ),
                };
                line += &format!(
                    "meeting:{};{each};{stored};;",
                    format!("{:?}", m.on_span).replace(['|', ';', '\n'], " ")
                );
            }
        }
        Err(refusal) => {
            line += &format!("refusal:found={};", refusal.found.len());
            for w in &refusal.windows {
                line += &format!("{};", format!("{:?}", w.why).replace(['|', ';', '\n'], " "));
            }
        }
    }
    println!("{line}");
    brackets
}

fn dump(fixtures: &[Fx]) {
    for fx in fixtures {
        println!("{}", fx_line(fx));
        let net = fx.net();
        let f = run(fx, "f64", &net, &fx.surface, fx.span, &|x| (x, x));
        let point = |x: f64| Interval::from_bounds(x, x);
        let mut fat_net = net.map_scalar(point);
        if fx.fat > 0.0 {
            let w = fx.fat;
            fat_net =
                fat_net.map_points(|p| Point3::new(p.x, p.y, p.z + Interval::from_bounds(-w, w)));
        }
        let fat_surface = fx.surface.map_scalar(geom_core::lift::Stated(&point));
        run(
            fx,
            "interval",
            &fat_net,
            &fat_surface,
            (point(fx.span.0), point(fx.span.1)),
            &|x| (x.lo(), x.hi()),
        );
        // A dual whose every datum carries a tangent.
        let lift = |x: f64| Dual64::new(x, 0.37 + x);
        let d = run(
            fx,
            "dual",
            &net.map_scalar(lift),
            &fx.surface.map_scalar(geom_core::lift::Stated(&lift)),
            (lift(fx.span.0), lift(fx.span.1)),
            &|x| (x.value, x.value),
        );
        let bits = |v: &Vec<[f64; 4]>| -> Vec<[u64; 4]> {
            v.iter().map(|b| b.map(f64::to_bits)).collect()
        };
        if bits(&f) != bits(&d) {
            println!("DUALDIFF|{}|{f:?}|{d:?}", fx.label);
        }
    }
}

#[test]
fn r1_dump_the_prs_fixtures() {
    dump(&the_prs());
}

#[test]
fn r1_dump_my_fixtures() {
    dump(&mine());
}

/// Why the door refuses the walk's own bracket `Unbracketed` at
/// `Interval` on a curved rational carrier against a 1 km cylinder: the
/// residual's enclosure at the bracket's ends as the walk reads it (at
/// the whole end) and as the door does (at the end's outer point).
#[test]
fn r1_diag_the_door_refuses_the_walks_own_bracket() {
    for fx in mine() {
        if !fx.label.starts_with("curved rational cylinder")
            && !fx.label.starts_with("curved rational sphere")
        {
            continue;
        }
        let point = |x: f64| Interval::from_bounds(x, x);
        let net = fx.net().map_scalar(point);
        let surface = fx.surface.map_scalar(geom_core::lift::Stated(&point));
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (point(fx.span.0), point(fx.span.1)));
        let walked = super::method(&span, &surface, band());
        for held in &walked.held {
            let Held::Composite(bracket) = held else {
                panic!("composite");
            };
            let (lo, hi) = bracket.ends();
            let walk = |t: Interval| crate::implicit_residual(&surface, net.eval(t));
            let door = |t: f64| crate::implicit_residual(&surface, carrier.eval_at(t));
            let show = |x: Interval| format!("[{:e}, {:e}]", x.lo(), x.hi());
            println!(
                "DIAG|{}|walk lo {} hi {}|door lo {} hi {}|product {}",
                fx.label,
                show(walk(lo)),
                show(walk(hi)),
                show(door(lo.lo())),
                show(door(hi.hi())),
                show(door(lo.lo()) * door(hi.hi())),
            );
        }
    }
}

// ---------------------------------------------------------------------
// Review rows (lane r1). Each `r1_red_*` row is RED at PR 9147's frozen
// head `4c9c76dfd` and states what the PR body says holds.

/// **The door admits the bracket the walk itself closed.** RED at the
/// head, at `Interval` on point data: on a curved rational cubic against
/// a 1 km cylinder (and a 500 m sphere) the walk proves the residual's
/// side at the whole of each end, and the door reads it again at the
/// end's outer point, where the enclosure touches zero: it refuses
/// `StoreRefusal::Unbracketed`, which the PR body says only a mis-built
/// proposal reaches. Main stores all three crossings of each.
#[test]
fn r1_red_the_door_admits_the_walks_own_bracket_at_interval() {
    let mut refused = Vec::new();
    for fx in mine() {
        if !fx.label.starts_with("curved rational") {
            continue;
        }
        let point = |x: f64| Interval::from_bounds(x, x);
        let net = fx.net().map_scalar(point);
        let surface = fx.surface.map_scalar(geom_core::lift::Stated(&point));
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (point(fx.span.0), point(fx.span.1)));
        let Ok(found) = crate::curve_face::cross(&span, &surface, band()) else {
            continue;
        };
        for m in &found.meetings {
            if let Err(e) = m.place.stored(&span, &surface, band()) {
                refused.push(format!("{}: {e:?}", fx.label));
            }
        }
    }
    assert!(
        refused.is_empty(),
        "the door refused the walk's own proposals: {refused:#?}"
    );
}

/// **At `f64` a crossing's bracket is two adjacent scalars, and
/// `decide_each` reads it** (the PR body's "at f64 one or two scalars").
/// RED at the head: a crossing at the parameter `10⁻⁵` of a 1 km
/// segment, 1 cm (ten million zero bands) from the span's start, is
/// closed by `BISECTIONS = 64` halvings from `[0, 1]` on a bracket 32
/// floats long, and `Place::decide_each` answers `Each::Stretch`.
#[test]
fn r1_red_a_crossing_near_parameter_zero_closes_to_adjacent_scalars() {
    let fx = mine()
        .into_iter()
        .find(|fx| fx.label == "near-zero-parameter plane t*=0.00001")
        .unwrap();
    let net = fx.net();
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, fx.span);
    let walked = super::method(&span, &fx.surface, band());
    let [Held::Composite(bracket)] = &walked.held[..] else {
        panic!("one crossing");
    };
    let (lo, hi) = bracket.ends();
    let found = crate::curve_face::cross(&span, &fx.surface, band()).unwrap();
    let each = found.meetings[0].place.decide_each(|_| true);
    assert!(
        (hi == lo || hi == lo.next_up()) && matches!(each, Each::Every(_)),
        "the bracket ({lo:e}, {hi:e}) is {} floats long, and decide_each is a stretch: {}",
        hi.to_bits() - lo.to_bits(),
        matches!(each, Each::Stretch)
    );
}

/// **At `Interval` `decide_each` reads a crossing's bracket** (the PR
/// body: "ends that overlap are read at both; ends the scalar orders
/// apart are halved up to four scalars"). RED at the head: on the PR's
/// own plane fixture, point data, it is `Each::Stretch`; so it is on
/// every crossing of this module's fixtures at `Interval` (the two ends
/// are each proved on a side, so they never overlap, and a halving of
/// two enclosures never lands on one of them).
#[test]
fn r1_red_at_interval_decide_each_reads_a_crossings_bracket() {
    let fx = &the_prs()[0];
    let point = |x: f64| Interval::from_bounds(x, x);
    let net = fx.net().map_scalar(point);
    let surface = fx.surface.map_scalar(geom_core::lift::Stated(&point));
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (point(0.0), point(1.0)));
    let found = crate::curve_face::cross(&span, &surface, band()).unwrap();
    let each = found.meetings[0].place.decide_each(|_| true);
    assert!(
        matches!(each, Each::Every(_)),
        "{}: decide_each at Interval is a stretch",
        fx.label
    );
}
