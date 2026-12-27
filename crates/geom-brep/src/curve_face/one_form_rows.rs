//! **Every spelling of a surface's canonical form, read on one pose for
//! each kind and held to each other.** The form is
//! [`CanonicalSurface`]'s polynomial `f` in the surface's chart frame.
//! Each reader forms it in the basis of its own carrier; at one point of
//! that carrier they are one number.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::canonical_form::CanonicalSurface;
use geom_core::interval::certification::Certification as _;
use geom_core::spline::compose::patch::{PatchComposite, PatchSpans, canonical_patch_composite};
use geom_core::spline::compose::{
    CurveCertData, ImplicitSurface, canonical_composite, implicit_composite,
};
use geom_core::spline::{KnotVector, TensorCoeffs};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, UnitVec3, Vec3};

use super::end_root;
use super::line_quadric::{self, Centred, LineTorusQuartic};
use crate::conic_distance::{self, ConicDistance};
use crate::curve_pair::SpanEnd;
use crate::ssi::compensated::ErrorBounded;
use crate::ssi::enclose::{Box3, implicit_enclosure};
use crate::ssi::residual::ImplicitForm;

/// The run of each carrier read, and the parameters it is read at: its
/// two ends and three inside.
const RUN: (f64, f64) = (0.0, 0.75);
const AT: [f64; 5] = [0.0, 0.125, 0.375, 0.5, 0.75];

/// A run of the line that ends short of its nearest approach to every
/// axis here: a line door expands its quadratic about the run's end there,
/// where the slope is not zero, so its middle coefficient is read.
const SHORT: (f64, f64) = (-3.0, -2.0);

/// A tilted frame off the origin, so that no coordinate or axis part
/// vanishes.
fn frame() -> geom::Frame<f64> {
    let axis = Vec3::new(0.3, -0.4, 0.8).normalize();
    let u = axis.cross(Vec3::new(1.0, 0.2, 0.1)).normalize();
    geom::Frame::new(Point3::new(0.4, -0.7, 0.3), axis, u)
}

/// One surface of each kind that has a canonical form at every reader, and a
/// second cone wide enough that its slope is far from its half-angle.
fn surfaces() -> [Surface<f64>; 6] {
    let tol = geom_core::Tol::witness();
    let frame = frame();
    [
        Surface::Plane { frame },
        Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(0.6, tol),
        },
        Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(0.9, tol),
        },
        Surface::Cone(geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture_half_angle(0.5),
        )),
        Surface::Cone(geom::Cone::at_apex(frame, geom::ConeSlope::fixture(3.0))),
        Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(1.3, 0.4, tol),
        },
    ]
}

fn mid(x: Interval) -> f64 {
    assert!(x.is_certified(), "an uncertified reading {x:?}");
    f64::midpoint(x.lo(), x.hi())
}

/// `Σ c_j·s^j`.
fn horner(c: &[f64], s: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, x| acc * s + x)
}

fn raw(p: Point3<f64>) -> [f64; 3] {
    [p.x, p.y, p.z]
}

/// `f` at `p` from the point's residual in metres, and from the box
/// reading's: `f` is each times a factor positive off the axis and the
/// apex.
fn from_the_residuals(s: &Surface<f64>, p: Point3<f64>) -> [f64; 2] {
    let axis = geom::Line {
        origin: s.frame().unwrap().origin(),
        dir: s.frame().unwrap().axis_unit(),
    };
    let rho = axis.offset(p).norm();
    let h = (p - axis.origin).dot(axis.dir.get());
    let factor = match *s {
        Surface::Plane { .. } => 1.0,
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => 2.0 * radius.get(),
        Surface::Cone(cone) => {
            let (sin, cos) = cone.slope().sin_cos();
            rho * cos + h.abs() * sin
        }
        Surface::Torus { ring, .. } => {
            let (big, r) = (ring.major_radius(), ring.minor_radius());
            2.0 * r * ((rho + big).powi(2) + h.powi(2) - r.powi(2))
        }
        _ => panic!("no canonical form"),
    };
    // The box reading divides a torus's form by its sum squared, and not by
    // the distance's other factor.
    let boxed = match *s {
        Surface::Torus { ring, .. } => {
            let (big, r) = (ring.major_radius(), ring.minor_radius());
            4.0 * r * (rho.powi(2) + h.powi(2) + big.powi(2) - r.powi(2))
        }
        _ => factor,
    };
    [
        crate::implicit_residual(s, p) * factor,
        mid(implicit_enclosure(s, Box3::between(p, p))) * boxed,
    ]
}

/// The readings at a point of any carrier.
fn at_a_point(s: &Surface<f64>, p: Point3<f64>, out: &mut Vec<(&'static str, f64)>) {
    let [residual, boxed] = from_the_residuals(s, p);
    out.push(("implicit_residual", residual));
    out.push(("implicit_enclosure", boxed));
    let form = ImplicitForm::of(s).unwrap();
    out.push(("ImplicitForm", mid(form.value(form.framed_point(p)))));
    let fine = form.value_at(&raw(p).map(ErrorBounded::exact)).unwrap();
    out.push(("ImplicitForm, finely", mid(fine)));
}

/// The end-root door's composite at `t`, read from the run's `end`.
fn from_the_end(s: &Surface<f64>, c: &Curve3<f64>, end: SpanEnd, t: f64) -> f64 {
    let local = end_root::local(c, RUN, end).unwrap();
    let (n, _) = end_root::composite(s, &local).unwrap();
    let gone = match end {
        SpanEnd::Start => t - RUN.0,
        SpanEnd::Stop => RUN.1 - t,
    };
    let along = match c {
        Curve3::Line(_) => gone,
        _ => (gone / 2.0).tan(),
    };
    // The numerator is over the power of the weight that its degree in the
    // point makes: one on the plane, four on the torus, two between.
    let power = match s {
        Surface::Plane { .. } => 1,
        Surface::Torus { .. } => 4,
        _ => 2,
    };
    let w = match c {
        Curve3::Line(_) => 1.0,
        _ => 1.0 + along * along,
    };
    horner(&n.0, along) / w.powi(power)
}

/// The Bernstein composites along the line through `p` and `q`, at the
/// share `u` of the way: over its spans, over one piece, over the patch
/// ruled from it, and in world coordinates.
fn on_a_net(
    s: &Surface<f64>,
    (p, q): (Point3<f64>, Point3<f64>),
    u: f64,
    out: &mut Vec<(&'static str, f64)>,
) {
    let (coords, form, _) = super::composite::framed_form(s, &[p, q], &Interval::point).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let cuts: Vec<f64> = [u].into_iter().filter(|u| *u > 0.0 && *u < 1.0).collect();
    // A break value of a composite cut at `u` is its value there.
    let at_the_cut = |values: Vec<Interval>| mid(values[if u == 0.0 { 0 } else { 1 }]);

    // Weights off one, so that the weight's powers are read.
    let weights = [1.0, 1.75];
    let share = u * weights[0] / (u * weights[0] + (1.0 - u) * weights[1]);
    let share_cut: Vec<f64> = [share]
        .into_iter()
        .filter(|u| *u > 0.0 && *u < 1.0)
        .collect();
    let data = CurveCertData::new(&kv, &weights, &coords)
        .unwrap()
        .with_breaks(&share_cut);
    out.push((
        "canonical_composite",
        at_the_cut(canonical_composite(&data, &form).unwrap().break_values()),
    ));

    let world = [0, 1, 2].map(|d| vec![raw(p)[d], raw(q)[d]]);
    let world = world.map(|c| c.into_iter().map(Interval::point).collect::<Vec<_>>());
    let data = CurveCertData::new(&kv, &weights, &world)
        .unwrap()
        .with_breaks(&share_cut);
    if let Some(form) = world_form(s) {
        out.push((
            "implicit_composite",
            at_the_cut(implicit_composite(&data, &form).unwrap().break_values()),
        ));
    }

    let rows = coords
        .each_ref()
        .map(|c| [weights[0] * mid(c[0]), weights[1] * mid(c[1])]);
    let g = rows.each_ref().map(<[f64; 2]>::as_slice);
    let form_f64 = at_f64(&form);
    let piece = form_f64
        .piece_rows(g, &weights, form_f64.pose(g, &weights, |x| x))
        .unwrap();
    let bernstein = |row: &[f64]| {
        let n = row.len() - 1;
        row.iter()
            .enumerate()
            .map(|(k, c)| {
                c * geom_core::spline::pieces::binomial_rounded(n, k)
                    * share.powi(i32::try_from(k).unwrap())
                    * (1.0 - share).powi(i32::try_from(n - k).unwrap())
            })
            .sum::<f64>()
    };
    out.push(("piece_rows", bernstein(&piece.num) / bernstein(&piece.den)));

    // The patch ruled from the line, its rows one and the same: a corner
    // coefficient of a cell cut at `u` is the value there.
    let patch = |at: &dyn Fn(usize) -> Interval| {
        PatchSpans::decompose(&TensorCoeffs::from_fn(&kv, &kv, |i, _| at(i)), &cuts, &[])
    };
    let points = [0, 1, 2].map(|d| patch(&|i| coords[d][i]));
    let composite = canonical_patch_composite(&points, &patch(&|_| Interval::point(1.0)), &form);
    let PatchComposite { num, den } = &composite;
    let cell = usize::from(u > 0.0 && u < 1.0);
    let controls = PatchSpans::rational_cell_controls([num; 3], den, cell, 0).unwrap();
    let (value, _) = if u == 1.0 {
        controls[controls.len() - 1]
    } else {
        controls[0]
    };
    out.push(("canonical_patch_composite", mid(value.x)));
}

fn at_f64(form: &CanonicalSurface) -> CanonicalSurface<f64> {
    match *form {
        CanonicalSurface::Plane => CanonicalSurface::Plane,
        CanonicalSurface::Cylinder { radius } => CanonicalSurface::Cylinder {
            radius: mid(radius),
        },
        CanonicalSurface::Sphere { radius } => CanonicalSurface::Sphere {
            radius: mid(radius),
        },
        CanonicalSurface::Spheroid { equatorial, polar } => CanonicalSurface::Spheroid {
            equatorial: mid(equatorial),
            polar: mid(polar),
        },
        CanonicalSurface::Cone { radius, sin, cos } => CanonicalSurface::Cone {
            radius: mid(radius),
            sin: mid(sin),
            cos: mid(cos),
        },
        CanonicalSurface::Torus { major, minor } => CanonicalSurface::Torus {
            major: mid(major),
            minor: mid(minor),
        },
    }
}

/// The form in world coordinates, where the kind has one.
fn world_form(s: &Surface<f64>) -> Option<ImplicitSurface> {
    let frame = s.frame().unwrap();
    let (o, a) = (raw(frame.origin()), frame.axis());
    let axis = [a.x, a.y, a.z];
    match *s {
        Surface::Plane { .. } => Some(ImplicitSurface::Plane {
            point: o,
            normal: axis,
        }),
        Surface::Cylinder { radius, .. } => Some(ImplicitSurface::Cylinder {
            point: o,
            axis,
            radius: radius.get(),
        }),
        Surface::Sphere { radius, .. } => Some(ImplicitSurface::Sphere {
            center: o,
            radius: radius.get(),
        }),
        _ => None,
    }
}

/// The line doors' polynomials at `t`, where the kind has one.
fn on_a_line(s: &Surface<f64>, line: geom::Line<f64>, run: (f64, f64), t: f64) -> Option<f64> {
    let frame = s.frame().unwrap();
    let axis = geom::Line {
        origin: frame.origin(),
        dir: frame.axis_unit(),
    };
    let quadratic = |q: Centred<f64>| {
        let [a, b, c] = q.coeffs;
        horner(&[c, 2.0 * b, a], t - q.shift)
    };
    match *s {
        Surface::Cylinder { radius, .. } => Some(quadratic(line_quadric::wall_quadratic(
            line,
            (axis, radius.get()),
            run,
        ))),
        Surface::Sphere { radius, .. } => Some(quadratic(line_quadric::sphere_quadratic(
            (line.origin - axis.origin, line.dir.get()),
            radius.get(),
        ))),
        // The door's cone is negated.
        Surface::Cone(cone) => {
            let slope = cone.slope();
            Some(-quadratic(
                line_quadric::line_cone_quadratic(line, axis, slope, run).0,
            ))
        }
        Surface::Torus { ring, .. } => {
            let q = LineTorusQuartic::of(line, axis, ring.major_radius(), ring.minor_radius());
            Some(horner(&[q.s, q.q_hat, q.p, 0.0, 1.0], t + q.shift))
        }
        _ => None,
    }
}

/// The polynomial along a conic at `theta`, where the kind has one.
fn on_a_conic(s: &Surface<f64>, c: &Curve3<f64>, theta: f64) -> Option<f64> {
    let conic = c.conic().unwrap();
    let frame = s.frame().unwrap();
    let axis = geom::Line {
        origin: frame.origin(),
        dir: frame.axis_unit(),
    };
    let quadric = |h: crate::ConicForm<f64>| h.f.value_at(theta).value * h.per;
    match *s {
        Surface::Cylinder { radius, .. } => Some(quadric(crate::implicit::conic_cylinder_form(
            &conic,
            axis,
            radius.get(),
        ))),
        Surface::Sphere { radius, .. } => Some(quadric(crate::implicit::conic_sphere_form(
            &conic,
            axis.origin,
            radius.get(),
        ))),
        Surface::Cone(cone) => {
            let slope = cone.slope();
            Some(quadric(crate::implicit::conic_cone_form(
                &conic, axis, slope,
            )))
        }
        Surface::Torus { ring, .. } => Some(
            crate::implicit::conic_torus_form(
                &conic,
                axis,
                ring.major_radius(),
                ring.minor_radius(),
            )
            .f
            .value_at(theta)
            .value,
        ),
        _ => None,
    }
}

/// The conic distance's step on a torus, `F` and its three derivatives.
fn step_jet(s: &Surface<f64>, c: &Curve3<f64>, theta: f64) -> Option<[f64; 4]> {
    let conic = c.conic().unwrap();
    let surface = conic_distance::Surface::of(s).filter(|s| s.steps_the_quartic().is_some())?;
    Some(ConicDistance::new(&conic, surface).step_jet(theta))
}

/// **The conic distance's step has the conic form's derivatives.** Its
/// value is a product read off the distance; its derivatives are the
/// expanded form's, spelled there again.
#[test]
fn the_conic_distances_step_is_the_forms_jet() {
    let c = circle();
    let torus = &surfaces()[5];
    let Surface::Torus { frame, ring } = *torus else {
        panic!("the last kind is the torus");
    };
    let axis = geom::Line {
        origin: frame.origin(),
        dir: frame.axis_unit(),
    };
    let radii = (ring.major_radius(), ring.minor_radius());
    let form = crate::implicit::conic_torus_form(&c.conic().unwrap(), axis, radii.0, radii.1).f;
    for t in AT {
        let step = step_jet(torus, &c, t).unwrap();
        let jet = form.jet_at(t).map(|x| x.value);
        for (k, (a, b)) in step.iter().zip(jet).enumerate() {
            assert!(
                (a - b).abs() < 1e-12 * b.abs().max(1.0),
                "derivative {k} at {t}: the step's {a}, the form's {b}"
            );
        }
    }
}

/// The circle read against each kind.
fn circle() -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.7, -0.1, 0.5),
        Vec3::new(0.5, 0.6, -0.3).normalize(),
        geom_core::Size::fixture(0.8),
        Vec3::new(0.6, -0.5, 0.0).normalize(),
    )
}

/// **The spellings agree**, each with every other, at five points of a
/// line and of a circle against each kind, to rounding. Red where one
/// spelling's coefficient, sign or power of the weight drifts.
#[test]
fn the_canonical_forms_spellings_read_one_number() {
    let line = geom::Line {
        origin: Point3::new(0.9, 0.2, -0.4),
        dir: UnitVec3::along(Vec3::new(-0.6, 0.5, 0.7)),
    };
    let circle = circle();
    for s in &surfaces() {
        for t in AT {
            let straight = Curve3::Line(line);
            let mut on_line = Vec::new();
            at_a_point(s, straight.eval(t), &mut on_line);
            on_a_net(
                s,
                (straight.eval(RUN.0), straight.eval(RUN.1)),
                (t - RUN.0) / (RUN.1 - RUN.0),
                &mut on_line,
            );
            for (name, run) in [("line_quadric", RUN), ("line_quadric, short", SHORT)] {
                on_line.extend(on_a_line(s, line, run, t).map(|f| (name, f)));
            }
            let mut on_circle = Vec::new();
            at_a_point(s, circle.eval(t), &mut on_circle);
            on_circle.extend(on_a_conic(s, &circle, t).map(|f| ("conic form", f)));
            for (c, readings) in [(&straight, &mut on_line), (&circle, &mut on_circle)] {
                readings.push(("end_root, start", from_the_end(s, c, SpanEnd::Start, t)));
                readings.push(("end_root, end", from_the_end(s, c, SpanEnd::Stop, t)));
                let (_, first) = readings[0];
                for (name, f) in readings.iter() {
                    assert!(
                        (f - first).abs() < 1e-13,
                        "{:?} along {:?} at {t}: {name} reads {f}, of {readings:?}",
                        s.kind(),
                        c.kind(),
                    );
                }
            }
        }
    }
}

/// **A spheroid's composites and end-root door read its canonical form**,
/// flat and long, at five points of a line: `ρ² + (a/c)²·h² − a²`, formed
/// here off the point's own offsets. An intersection's certificate takes no
/// spheroid, so its readings are not among these.
#[test]
fn a_spheroids_form_is_one_number_at_the_doors_that_read_it() {
    let line = geom::Line {
        origin: Point3::new(0.9, 0.2, -0.4),
        dir: UnitVec3::along(Vec3::new(-0.6, 0.5, 0.7)),
    };
    let frame = frame();
    for (a, c) in [(0.9, 0.5), (0.6, 1.3)] {
        let s = Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
        };
        for t in AT {
            let straight = Curve3::Line(line);
            let (x, y, h) = frame.local(straight.eval(t));
            let form = x * x + y * y + (a / c * h).powi(2) - a * a;
            let mut readings = Vec::new();
            on_a_net(
                &s,
                (straight.eval(RUN.0), straight.eval(RUN.1)),
                (t - RUN.0) / (RUN.1 - RUN.0),
                &mut readings,
            );
            for (name, end) in [("start", SpanEnd::Start), ("end", SpanEnd::Stop)] {
                readings.push((name, from_the_end(&s, &straight, end, t)));
            }
            for (name, f) in &readings {
                assert!(
                    (f - form).abs() < 1e-13,
                    "({a}, {c}) at {t}: {name} reads {f}, not {form}"
                );
            }
        }
    }
}

/// **The end-root door's gradient is its composite's**: along a line the
/// composite's first coefficient is the form's derivative in the line's
/// direction, so over three orthogonal lines through one point the norm of
/// the three is the gradient's. The door answers the norm alone, which a
/// component of the wrong sign leaves as it is: `geom_core::canonical_form`
/// holds the components (`a_gradients_components_are_the_forms_slopes`).
#[test]
fn an_ends_gradient_is_its_composites_slopes() {
    let at = Point3::new(0.9, 0.2, -0.4);
    for s in &surfaces() {
        let ways = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let reads = ways.map(|way| {
            let line = Curve3::Line(geom::Line {
                origin: at,
                dir: UnitVec3::along(way),
            });
            let local = end_root::local(&line, RUN, SpanEnd::Start).unwrap();
            let (n, gradient) = end_root::composite(s, &local).unwrap();
            (n.at(1), gradient)
        });
        let slopes = Vec3::new(reads[0].0, reads[1].0, reads[2].0).norm();
        for (_, gradient) in reads {
            assert!(
                (gradient - slopes).abs() < 1e-13 * slopes.max(1.0),
                "{:?}: the gradient {gradient} of slopes {slopes}",
                s.kind(),
            );
        }
    }
}
