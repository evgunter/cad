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
        let (crosses, closing) = match bracket {
            super::Bracket::Crossing(_, super::Closing::Proved) => (true, "steep"),
            super::Bracket::Crossing(_, super::Closing::Band) => (true, "band"),
            super::Bracket::Crossing(_, super::Closing::Joined { .. }) => (true, "joined"),
            super::Bracket::End(_) => (false, "end"),
        };
        let (t, lo, hi, len) = (b(*t), b(lo), b(hi), b(bracket.length()));
        brackets.push([lo.0, lo.1, hi.0, hi.1]);
        line += &format!(
            "root:{:?},{:?},{:?},{:?},{:?},{:?},{},{:?},{closing};",
            t.0, t.1, lo.0, lo.1, hi.0, hi.1, crosses, len.1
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
                let own = match m.on_span {
                    crate::curve_face::OnSpan::Joined { several, .. } => {
                        let kind = crate::curve_face::JoinedKind::of(m.kind, Some(&found.pose));
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            crate::curve_face::own_place(&span, &m.place, several, kind, band())
                        })) {
                            Ok(crate::curve_face::OwnPlace::Inside(_)) => "own=inside",
                            Ok(crate::curve_face::OwnPlace::Past) => "own=past",
                            Ok(crate::curve_face::OwnPlace::Window(..)) => "own=window",
                            Ok(crate::curve_face::OwnPlace::Several) => "own=several",
                            Err(_) => "own=PANIC",
                        }
                    }
                    _ => "own=-",
                };
                line += &format!(
                    "meeting:{} {own};{each};{stored};;",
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

/// A tiny generator for the random steep battery.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

/// A curved Bézier of `degree` about `q`, of extent `size`, against a
/// surface of `kind` through its point at `t_star` at the sine `sin`.
#[allow(clippy::too_many_arguments)]
fn bent(
    label: &str,
    rng: &mut Lcg,
    degree: usize,
    q: Point3<f64>,
    size: f64,
    kind: &str,
    radii: (f64, f64),
    sin: f64,
    wiggle: f64,
) -> Fx {
    let d = unit(Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    ));
    #[allow(clippy::cast_precision_loss)]
    let control: Vec<Point3<f64>> = (0..=degree)
        .map(|i| {
            let s = i as f64 / degree as f64 - 0.4;
            q + d * (s * size)
                + Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ) * (wiggle * size)
        })
        .collect();
    let weights: Vec<f64> = (0..=degree).map(|_| rng.range(0.7, 1.4)).collect();
    let mut fx = Fx {
        label: label.to_owned(),
        surface: ground(),
        degree,
        knots: bezier_knots(degree),
        control,
        weights,
        span: (0.0, 1.0),
        fat: 0.0,
    };
    let net = fx.net();
    let t_star = rng.range(0.25, 0.6);
    let p = net.eval(t_star);
    let h = 1e-6;
    let dir = unit(net.eval(t_star + h) - net.eval(t_star - h));
    let side = unit(dir.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = dir * sin + side * (1.0f64 - sin * sin).sqrt();
    fx.surface = through(kind, p, n, radii);
    fx
}

/// The delta's fixtures: shallow crossings down to the least sine a
/// span reads, parts far from the world's origin, surfaces whose stated
/// origin stands past the box, and a random steep battery.
pub(super) fn delta() -> Vec<Fx> {
    let mut out = Vec::new();
    // Straight shallow crossings about a point near and far from the origin.
    for (place, q) in [
        ("near", Point3::new(0.13, -0.27, 0.41)),
        ("far", Point3::new(520.0, -480.0, 610.0)),
    ] {
        for (kind, size) in [
            ("plane", (0.0, 0.0)),
            ("cylinder", (1000.0, 0.0)),
            ("cylinder", (30.0, 0.0)),
            ("sphere", (1000.0, 0.0)),
            ("sphere", (5.0, 0.0)),
            ("torus", (100.0, 0.1)),
            ("torus", (900.0, 50.0)),
            ("torus", (3.0, 1.0)),
            ("cylinder", (1.0e5, 0.0)),
            ("cylinder", (1.0e6, 0.0)),
            ("sphere", (1.0e6, 0.0)),
        ] {
            for sin in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 3e-6, 1e-6, 3e-7, 1e-7, 1e-8] {
                let curve = if kind == "torus" { size.1 } else { size.0 };
                // Half the chord the surface's curvature leaves the line.
                let len: f64 = if kind == "plane" {
                    10.0
                } else {
                    f64::min(0.5 * curve * sin, 10.0)
                };
                let d = unit(Vec3::new(0.61, 0.33, -0.2));
                let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
                let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
                out.push(seg(
                    &format!("delta shallow {place} {kind} {size:?} sin={sin}"),
                    through(kind, q, n, size),
                    3,
                    q - d * (0.37 * len),
                    q + d * (0.63 * len),
                ));
            }
        }
    }
    // The random steep battery: every degree the composite admits.
    let mut rng = Lcg(0x5eed_0001);
    for i in 0..240 {
        let degree = [2, 3, 3, 5, 7, 9][i % 6];
        let (kind, radii) = [
            ("plane", (0.0, 0.0)),
            ("cylinder", (40.0, 0.0)),
            ("cylinder", (900.0, 0.0)),
            ("sphere", (300.0, 0.0)),
            ("torus", (60.0, 4.0)),
            ("sphere", (2.0, 0.0)),
            ("cylinder", (0.5, 0.0)),
        ][i % 7];
        let far = [0.0, 30.0, 300.0, 550.0][i % 4];
        let q = Point3::new(
            rng.range(-1.0, 1.0) * far + 0.3,
            rng.range(-1.0, 1.0) * far - 0.2,
            rng.range(-1.0, 1.0) * far + 0.1,
        );
        let sin = [1.0, 0.5, 0.1, 0.03, 0.01][i % 5];
        let size: f64 = [0.05, 0.5, 3.0][i % 3];
        let size = if kind == "torus" { size.min(1.0) } else { size };
        out.push(bent(
            &format!("delta steep #{i} deg={degree} {kind} {radii:?} far={far} sin={sin}"),
            &mut rng,
            degree,
            q,
            size,
            kind,
            radii,
            sin,
            0.05,
        ));
    }
    out
}

#[test]
fn r1_dump_delta_fixtures() {
    dump(&delta());
}

/// **Review r1 (delta): a crossing within the band's run of a knot,
/// posed shallow, is placed.** Red at `ad27299cd`, green at `900679ed`. The cubic B-spline of
/// [`knotted`] crosses the ground at a slope of `3·10⁻³` three zero
/// bands past its interior knot, nothing else near it. Posed shallow,
/// the knot arm hands [`super::walk`]'s `closed` the two pieces' runs,
/// whose ends are by construction where the form first reads past the
/// band; the residual read there against the same band is a hair inside
/// its escalation, and the crossing refuses `Touch`
/// (`spline_composite_bracket_band`). The first frozen head stored it.
#[test]
fn r1_a_knot_crossing_posed_shallow_is_placed_probe() {
    let fx = mine()
        .into_iter()
        .find(|fx| fx.label == "knot plane slope=0.003 delta=3z")
        .unwrap();
    let net = fx.net();
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, fx.span);
    let default = Band::new(ZERO, 10.0 * ZERO).unwrap();
    let found = crate::curve_face::cross(&span, &fx.surface, default);
    assert!(
        matches!(&found, Ok(found) if found.meetings.len() == 1),
        "one crossing three bands past the knot: {found:?}"
    );
}
