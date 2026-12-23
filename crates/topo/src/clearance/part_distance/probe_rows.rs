//! Reviewer probes of the half-plane floor ([`super::off_round_along`],
//! `geom::cover::off_meridian`, `geom::cover::arc_off_round`): each floor
//! beside a distance sampled off the surface's own chart, never off the
//! formula under test.

use geom::{Curve3, Surface};
use geom_core::{Interval, Point3, Tol, UnitVec3, Vec3};

use super::{Stretch, off_round_along, piece_of};

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// In `(-1, 1)`.
    fn sym(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.unit() * of.len() as f64) as usize % of.len()]
    }
    fn vec(&mut self) -> Vec3<f64> {
        Vec3::new(self.sym(), self.sym(), self.sym())
    }
}

fn frame_of(surface: &Surface<f64>) -> geom::Frame<f64> {
    match surface {
        Surface::Sphere { frame, .. }
        | Surface::Cylinder { frame, .. }
        | Surface::Cone { frame, .. }
        | Surface::Torus { frame, .. }
        | Surface::Spindle { frame, .. } => *frame,
        _ => unreachable!(),
    }
}

/// The chart's `v` range that sweeps the whole meridian, and how many
/// polyline pieces read it (straight meridians need few).
fn v_range(surface: &Surface<f64>) -> (f64, f64) {
    use core::f64::consts::{FRAC_PI_2, TAU};
    match surface {
        Surface::Sphere { .. } => (-FRAC_PI_2, FRAC_PI_2),
        Surface::Cylinder { .. } | Surface::Cone { .. } => (-64.0, 64.0),
        Surface::Torus { .. } => (0.0, TAU),
        Surface::Spindle { sheet, .. } => {
            let (major, minor) = sheet.radii();
            let end = (-major / minor).clamp(-1.0, 1.0).acos();
            (-end, end)
        }
        _ => unreachable!(),
    }
}

fn rho_h(frame: &geom::Frame<f64>, p: Point3<f64>) -> (f64, f64) {
    let a = frame.axis_unit().get();
    let w = p - frame.origin();
    let h = w.dot(a);
    ((w - a * h).norm(), h)
}

/// The meridian as the chart draws it, in `(ρ, h)`, an even count of
/// pieces so that `v = 0` (a cone's apex) is a vertex.
fn meridian(surface: &Surface<f64>, n: usize) -> Vec<(f64, f64)> {
    let frame = frame_of(surface);
    let (v0, v1) = v_range(surface);
    (0..=n)
        .map(|i| {
            let v = v0 + (v1 - v0) * i as f64 / n as f64;
            rho_h(&frame, surface.eval(0.37, v))
        })
        .collect()
}

/// The least distance found from `(r, h)` to the chart's own meridian
/// points: `coarse` is `meridian(surface, n)`, refined about its nearest.
/// Every value is a distance to a point of the surface, so no less than
/// the distance to it.
fn to_meridian(surface: &Surface<f64>, coarse: &[(f64, f64)], (r, h): (f64, f64)) -> f64 {
    let frame = frame_of(surface);
    let (v0, v1) = v_range(surface);
    let n = coarse.len() - 1;
    let d = |q: (f64, f64)| ((r - q.0).powi(2) + (h - q.1).powi(2)).sqrt();
    let (mut k, mut best) = (0, f64::INFINITY);
    for (i, q) in coarse.iter().enumerate() {
        if d(*q) < best {
            (k, best) = (i, d(*q));
        }
    }
    let mut at = v0 + (v1 - v0) * k as f64 / n as f64;
    let mut reach = (v1 - v0) / n as f64;
    for _ in 0..5 {
        let mut next = at;
        for j in -8..=8 {
            let v = (at + reach * f64::from(j) / 8.0).clamp(v0, v1);
            let got = d(rho_h(&frame, surface.eval(0.37, v)));
            if got < best {
                (best, next) = (got, v);
            }
        }
        at = next;
        reach /= 6.0;
    }
    best
}

#[allow(dead_code)]
fn to_polyline(line: &[(f64, f64)], (r, h): (f64, f64)) -> f64 {
    line.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let dd = dx * dx + dy * dy;
            let f = if dd > 0.0 {
                (((r - a.0) * dx + (h - a.1) * dy) / dd).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((r - a.0 - f * dx).powi(2) + (h - a.1 - f * dy).powi(2)).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

/// How far the polyline may stand inside a curved meridian.
fn sagitta(surface: &Surface<f64>, n: usize) -> f64 {
    let (v0, v1) = v_range(surface);
    let dv = (v1 - v0) / n as f64;
    let r = match surface {
        Surface::Sphere { radius, .. } => radius.get(),
        Surface::Torus { ring, .. } => ring.minor_radius(),
        Surface::Spindle { sheet, .. } => sheet.minor_radius(),
        _ => 0.0,
    };
    r * dv * dv / 8.0 * 1.01
}

fn surface(rng: &mut Rng, frame: geom::Frame<f64>) -> (&'static str, Surface<f64>) {
    let tol = Tol::witness();
    match (rng.unit() * 6.0) as u32 {
        0 => (
            "sphere",
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(rng.pick(&[1e-6, 1e-3, 0.5, 1.0, 2.0]), tol),
            },
        ),
        1 => (
            "cylinder",
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(rng.pick(&[1e-6, 1e-3, 0.5, 1.0, 2.0]), tol),
            },
        ),
        2 => (
            "cone",
            Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(rng.pick(&[1e-3, 0.01, 0.4, 0.785, 1.2, 1.55, 1.5699])),
            },
        ),
        3 => {
            let minor = rng.pick(&[1e-3, 0.3, 0.999]);
            (
                "ring",
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(rng.pick(&[1.0, 1.0 + 1e-6, 3.0]), minor, tol),
                },
            )
        }
        4 => (
            "apple",
            Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(rng.pick(&[1e-6, 0.1, 0.4, 0.79, 0.8 - 1e-7, 0.8]), 0.8, tol),
            },
        ),
        _ => (
            "lemon",
            Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(-rng.pick(&[1e-6, 0.1, 0.4, 0.79, 0.8 - 1e-6]), 0.8, tol),
            },
        ),
    }
}

/// A point special to the surface: on its axis, its apex or pole, its
/// centre, or anywhere.
fn special(rng: &mut Rng, s: &Surface<f64>) -> Point3<f64> {
    let frame = frame_of(s);
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let (v0, v1) = v_range(s);
    match (rng.unit() * 5.0) as u32 {
        0 => o,
        1 => o + a * (2.0 * rng.sym()),
        2 => s.eval(6.3 * rng.unit(), v0.max(-2.0)),
        3 => s.eval(6.3 * rng.unit(), v1.min(2.0)),
        _ => o + rng.vec() * 2.0,
    }
}

fn curve_through(
    rng: &mut Rng,
    s: &Surface<f64>,
    through: Point3<f64>,
) -> (&'static str, Curve3<f64>, (f64, f64)) {
    let frame = frame_of(s);
    let a = frame.axis_unit().get();
    let len = rng.pick(&[1e-6, 1e-3, 0.05, 0.3, 1.0, 3.0]);
    match (rng.unit() * 5.0) as u32 {
        0 => {
            // A line, as often along the axis or square to it as not.
            let d = match (rng.unit() * 4.0) as u32 {
                0 => a,
                1 => a + rng.vec() * 1e-6,
                2 => a.cross(rng.vec()),
                _ => rng.vec(),
            };
            let d = d * (1.0 / d.norm());
            let back = len * rng.unit();
            ("line", Curve3::line(through - d * back, UnitVec3::squared(d)), (0.0, len))
        }
        1 => {
            let n = rng.vec();
            let r = rng.pick(&[1e-3, 0.2, 1.0, 2.5]);
            let out = n.cross(rng.vec());
            let out = out * (r / out.norm());
            let c = Curve3::circle(through - out, n, geom_core::Size::fixture(r), out);
            let t0 = -rng.unit() * len.min(3.0) / r.max(0.3);
            ("circle", c, (t0, t0 + (len / r).min(6.0)))
        }
        2 => {
            let n = rng.vec();
            let (p, q) = (rng.pick(&[0.2, 1.0, 2.5]), rng.pick(&[0.05, 0.6, 1.5]));
            let out = n.cross(rng.vec());
            let out = out * (p / out.norm());
            let c = Curve3::ellipse(
                through - out,
                n,
                geom_core::Size::fixture(p),
                geom_core::Size::fixture(q),
                out,
            )
            .unwrap();
            let t0 = -rng.unit() * len.min(3.0);
            ("ellipse", c, (t0, t0 + len.min(6.0)))
        }
        3 => {
            let knots = geom_core::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let mut p = through;
            let mut net = vec![p];
            for _ in 0..3 {
                p = p + rng.vec() * len;
                net.push(p);
            }
            let w = vec![1.0, 0.5 + rng.unit(), 0.5 + rng.unit(), 1.0];
            let c = Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(knots, net, w).unwrap(),
            ));
            ("spline", c, (0.0, rng.pick(&[1e-3, 0.1, 0.5, 1.0])))
        }
        _ => {
            // A spiric about another axis: it passes through nothing
            // chosen, and is read for the from-below rows only.
            let band = geom_core::Band::linear(Tol::witness()).unwrap();
            let ax = rng.vec();
            let u = ax.cross(rng.vec());
            let c = Curve3::spiric(
                through,
                ax,
                u,
                geom::RingTorus::fixture(1.0, 0.3, Tol::witness()),
                0.2 + 0.4 * rng.unit(),
                band,
            )
            .unwrap();
            let t0 = 6.0 * rng.sym();
            ("spiric", c, (t0, t0 + len.min(6.0)))
        }
    }
}

fn frame(rng: &mut Rng, far: f64) -> geom::Frame<f64> {
    let axis = rng.vec();
    geom::Frame::new(
        Point3::new(far * rng.sym(), far * rng.sym(), far * rng.sym()),
        axis,
        axis.cross(rng.vec()),
    )
}

struct Floors {
    half_plane: f64,
    arc: f64,
    piece: f64,
}

fn floors(s: &Surface<f64>, c: &Curve3<f64>, t: (f64, f64)) -> Option<Floors> {
    let lifted = s.fixture_at(geom_core::lift::Certified);
    let icurve: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(c);
    let stretch = Stretch::of(&icurve, t)?;
    Some(Floors {
        half_plane: off_round_along(&lifted, &stretch),
        arc: geom::cover::arc_off_round(&lifted, &icurve, t),
        piece: piece_of(&icurve, t, &lifted).floor,
    })
}

/// **From below, against the chart's own meridian**: random surfaces of
/// revolution (radii and offsets down to 1e-6, a horn, a lemon a hair
/// from closing, cones a milliradian from a line and from a plane), in
/// random frames at the origin and 1e3 and 1e6 out, and lines, circles,
/// ellipses, rational cubics and spirics by special points of them. No
/// floor is past the least sampled distance to the meridian's polyline,
/// plus its sagitta and the frame's rounding.
#[test]
fn probe_no_floor_is_past_the_charts_own_meridian() {
    const M: usize = 400;
    const N: usize = 120;
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut wrong, mut read, mut tight) = (Vec::new(), 0usize, 0usize);
    let mut by_kind = std::collections::BTreeMap::<String, (usize, usize)>::new();
    for case in 0..5000 {
        let far = rng.pick(&[0.0, 1.0, 1e3, 1e6]);
        let fr0 = frame(&mut rng, far);
        let (kind, s) = surface(&mut rng, fr0);
        let by = special(&mut rng, &s);
        let (ckind, c, t) = curve_through(&mut rng, &s, by);
        let Some(f) = floors(&s, &c, t) else { continue };
        let line = meridian(&s, M);
        let fr = frame_of(&s);
        let least = (0..=N)
            .map(|i| to_meridian(&s, &line, rho_h(&fr, c.eval(t.0 + (t.1 - t.0) * i as f64 / N as f64))))
            .fold(f64::INFINITY, f64::min);
        let slack = 1e-13 * (1.0 + far);
        let entry = by_kind.entry(format!("{kind}/{ckind}")).or_default();
        entry.0 += 1;
        if f.half_plane > 0.0 {
            entry.1 += 1;
            read += 1;
            if f.half_plane > 0.5 * least {
                tight += 1;
            }
        }
        for (which, floor) in [("half-plane", f.half_plane), ("arc", f.arc), ("piece", f.piece)] {
            if !(floor <= least + slack) {
                wrong.push(format!(
                    "case {case} {kind} {s:?} / {ckind} {t:?} far {far:e}: {which} floor {floor:e} past {least:e}"
                ));
            }
        }
    }
    eprintln!("read above zero: {read}, past half the truth: {tight}\n{by_kind:#?}");
    assert!(wrong.is_empty(), "{} wrong\n{:#?}", wrong.len(), &wrong[..wrong.len().min(30)]);
}

/// **A stretch that passes through a point of the surface reads no
/// floor**: the point is the chart's own (`eval`), anywhere on it and at
/// its poles, apex and seams; the stretch passes through it or starts
/// there. Sharp: the truth is zero to the rounding of the point.
#[test]
fn probe_a_stretch_through_a_point_of_the_surface_reads_no_floor() {
    let mut rng = Rng(0xD1B5_4A32_D192_ED03);
    let mut wrong = Vec::new();
    let mut worst = 0.0_f64;
    for case in 0..8000 {
        let far = rng.pick(&[0.0, 1.0, 1e3, 1e6]);
        let fr0 = frame(&mut rng, far);
        let (kind, s) = surface(&mut rng, fr0);
        let (v0, v1) = v_range(&s);
        let v = match (rng.unit() * 6.0) as u32 {
            0 => v0.max(-3.0),
            1 => v1.min(3.0),
            2 => 0.0,
            3 => 1e-7 * rng.sym(),
            _ => v0.max(-3.0) + (v1.min(3.0) - v0.max(-3.0)) * rng.unit(),
        };
        let on = s.eval(6.3 * rng.unit(), v);
        let (ckind, c, t) = curve_through(&mut rng, &s, on);
        if ckind == "spiric" {
            continue;
        }
        let Some(f) = floors(&s, &c, t) else { continue };
        // The curve at its sampled nearest to `on`: what "through" rounds to.
        let miss = (0..=400)
            .map(|i| (c.eval(t.0 + (t.1 - t.0) * i as f64 / 400.0) - on).norm())
            .fold(f64::INFINITY, f64::min);
        let allowed = miss + 1e-13 * (1.0 + far);
        for (which, floor) in [("half-plane", f.half_plane), ("arc", f.arc), ("piece", f.piece)] {
            worst = worst.max(floor - miss);
            if !(floor <= allowed) {
                wrong.push(format!(
                    "case {case} {kind} {s:?} / {ckind} {t:?} far {far:e}: {which} floor {floor:e}, the curve {miss:e} from the point"
                ));
            }
        }
    }
    eprintln!("worst floor past the miss: {worst:e}");
    assert!(wrong.is_empty(), "{} wrong\n{:#?}", wrong.len(), &wrong[..wrong.len().min(30)]);
}

/// **From below, against the surface in space**: the distance read by
/// brute force over the chart's own points in `u` and `v`, with nothing
/// taken of its symmetry.
#[test]
fn probe_no_floor_is_past_the_surface_sampled_in_space() {
    let mut rng = Rng(0xA076_1D64_78BD_642F);
    let mut wrong = Vec::new();
    for case in 0..300 {
        let fr0 = frame(&mut rng, 1.0);
        let (kind, s) = surface(&mut rng, fr0);
        let by = special(&mut rng, &s);
        let (ckind, c, t) = curve_through(&mut rng, &s, by);
        let Some(f) = floors(&s, &c, t) else { continue };
        if f.piece == 0.0 {
            continue;
        }
        let (v0, v1) = v_range(&s);
        let (v0, v1) = (v0.max(-8.0), v1.min(8.0));
        let cloud: Vec<Point3<f64>> = (0..180)
            .flat_map(|i| (0..=160).map(move |j| (i, j)))
            .map(|(i, j)| {
                s.eval(
                    core::f64::consts::TAU * i as f64 / 180.0,
                    v0 + (v1 - v0) * j as f64 / 160.0,
                )
            })
            .collect();
        let least = (0..=12)
            .map(|i| c.eval(t.0 + (t.1 - t.0) * i as f64 / 12.0))
            .flat_map(|p| cloud.iter().map(move |q| (p - *q).norm()))
            .fold(f64::INFINITY, f64::min);
        for (which, floor) in [("half-plane", f.half_plane), ("arc", f.arc), ("piece", f.piece)] {
            if !(floor <= least) {
                wrong.push(format!(
                    "case {case} {kind} {s:?} / {ckind} {t:?}: {which} floor {floor:e} past {least:e}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{:#?}", wrong.len(), &wrong[..wrong.len().min(30)]);
}

/// What the reading costs a piece: `piece_of` timed with the reading on
/// and off, over a segment and an arc beside each carrier.
#[test]
fn probe_what_the_reading_costs_a_piece() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let tol = Tol::witness();
    let fr = frame(&mut rng, 1.0);
    let surfaces = [
        ("plane", Surface::Plane { frame: fr }),
        ("cylinder", Surface::Cylinder { frame: fr, radius: geom::Radius::fixture(0.5, tol) }),
        ("cone", Surface::Cone { frame: fr, half_angle: geom::HalfAngle::fixture(0.4) }),
        ("sphere", Surface::Sphere { frame: fr, radius: geom::Radius::fixture(0.5, tol) }),
        ("ring", Surface::Torus { frame: fr, ring: geom::RingTorus::fixture(1.0, 0.3, tol) }),
    ];
    for (name, s) in surfaces {
        let lifted = s.fixture_at(geom_core::lift::Certified);
        for ckind in ["line", "circle"] {
            let c = if ckind == "line" {
                let d = rng.vec();
                Curve3::line(Point3::new(0.3, 0.2, 0.1), UnitVec3::squared(d * (1.0 / d.norm())))
            } else {
                Curve3::circle(Point3::new(0.3, 0.2, 0.1), rng.vec(), geom_core::Size::fixture(0.7), Vec3::new(1.0, 0.1, 0.0))
            };
            let ic: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&c);
            let mut time = |off: bool| {
                super::AXIS_OFF.with(|f| f.set(off));
                let t = std::time::Instant::now();
                let mut sum = 0.0;
                for i in 0..1500 {
                    let t0 = 1e-5 * i as f64;
                    sum += piece_of(&ic, (t0, t0 + 0.3), &lifted).floor;
                }
                std::hint::black_box(sum);
                t.elapsed().as_secs_f64() / 1500.0
            };
            let (_, off, on, off2, on2) = (time(true), time(true), time(false), time(true), time(false));
            eprintln!("{name}/{ckind}: off {:.2}us on {:.2}us (+{:.1}%)", 1e6 * off.min(off2), 1e6 * on.min(on2), 100.0 * (on.min(on2) / off.min(off2) - 1.0));
        }
    }
    super::AXIS_OFF.with(|f| f.set(false));
}
