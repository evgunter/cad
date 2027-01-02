//! **The sphere's carrier-swap rows**: a sphere face bounded by rims,
//! meridians and tilted circles, with its circles rewritten as exact
//! rational quadratics so that each mints a projected image. Every
//! truth is the face's closed form, its area off the cap, zone and lune
//! areas and its vector area `A⃗ = ½∮(P − c)×P′` by composite Simpson
//! over each circle's own parametrization, in `f64`, independently of
//! the lane: the flux about a point is `s_f·r·|Ω| + (c − about)·A⃗`.
//!
//! The rows cover a face holding one pole, both, a pole on its loop, a
//! loop that winds through three chords, rings, both senses, and a
//! sphere `1e3` out.

use super::*;
use crate::pcurve_cache::{AxisMap, ChartMap};
use core::f64::consts::{FRAC_PI_2, PI, TAU};

/// Which name of its chart points a fixture's images carry.
#[derive(Clone, Copy)]
enum Name {
    /// As minted.
    Own,
    /// The sphere's twin `(u + π, π − v)`, harmonic edges and images
    /// alike.
    Twin,
    /// The images' levels shifted by a constant `by` that names no
    /// latitude, on the own name or the twin.
    Shifted {
        /// Whether the images are on the twin first.
        twin: bool,
        /// The shift (rad).
        by: f64,
    },
}

impl Name {
    fn twin(self) -> bool {
        matches!(self, Self::Twin | Self::Shifted { twin: true, .. })
    }
}

/// A sphere `c + r·(cos v·(cos u·û + sin u·ŵ) + sin v·â)`, `ŵ = â × û`.
#[derive(Clone, Copy)]
struct Ball {
    c: Point3<f64>,
    axis: Vec3<f64>,
    u_ref: Vec3<f64>,
    r: f64,
}

impl Ball {
    fn tilted(c: Point3<f64>, r: f64) -> Self {
        let axis = Vec3::new(0.2, -0.3, 1.0);
        let axis = axis / axis.norm();
        let u_ref = axis.cross(Vec3::new(1.0, 0.0, 0.0));
        Self {
            c,
            axis,
            u_ref: u_ref / u_ref.norm(),
            r,
        }
    }

    fn w(self) -> Vec3<f64> {
        self.axis.cross(self.u_ref)
    }

    fn radial(self, u: f64) -> Vec3<f64> {
        self.u_ref * u.cos() + self.w() * u.sin()
    }

    /// The unit direction of the chart point `(u, v)` from the centre.
    fn dir(self, u: f64, v: f64) -> Vec3<f64> {
        self.radial(u) * v.cos() + self.axis * v.sin()
    }

    fn surface(self) -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(self.c, self.axis, self.u_ref),
            radius: geom::Radius::fixture(self.r, geom_core::Tol::witness()),
        }
    }

    fn sphere_area(self) -> f64 {
        2.0 * TAU * self.r * self.r
    }

    /// The area of the cap of angular radius `theta`.
    fn cap(self, theta: f64) -> f64 {
        TAU * self.r * self.r * (1.0 - theta.cos())
    }
}

/// A circle `q + ρ·(cos φ·e₁ + sin φ·e₂)` over `[φ₀, φ₁]`, traversed
/// forward or back.
#[derive(Clone, Copy)]
struct Arc {
    q: Point3<f64>,
    e1: Vec3<f64>,
    e2: Vec3<f64>,
    rho: f64,
    phi: (f64, f64),
    forward: bool,
    /// Whether both ends are on the sphere's pole: the net is then refined
    /// toward each, as a marched section's is, and its ends are stated.
    pole_ends: bool,
}

/// The knots a net with pole ends is refined at, from each end: the first
/// span is `10⁻⁶` of the edge.
const BY_THE_POLE: [f64; 2] = [1e-6, 1e-2];

impl Arc {
    fn at(self, phi: f64) -> Point3<f64> {
        self.q + (self.e1 * phi.cos() + self.e2 * phi.sin()) * self.rho
    }

    /// The rim `v = level` from `u = a` to `u = b` (its parameter is `u`).
    fn rim(ball: Ball, level: f64, (a, b): (f64, f64), forward: bool) -> Self {
        Self {
            q: ball.c + ball.axis * (ball.r * level.sin()),
            e1: ball.u_ref,
            e2: ball.w(),
            rho: ball.r * level.cos(),
            phi: (a, b),
            forward,
            pole_ends: false,
        }
    }

    /// The meridian `u = at` from `v = a` to `v = b` (its parameter is
    /// `v`).
    fn meridian(ball: Ball, at: f64, (a, b): (f64, f64), forward: bool) -> Self {
        Self {
            q: ball.c,
            e1: ball.radial(at),
            e2: ball.axis,
            rho: ball.r,
            phi: (a, b),
            forward,
            pole_ends: false,
        }
    }

    /// The whole circle at angular radius `theta` about the direction
    /// `(u, v)`, wound about it as `forward` says: forward, its inside is
    /// on its left under the outward normal.
    fn tilted(ball: Ball, (u, v): (f64, f64), theta: f64, forward: bool) -> Self {
        let d = ball.dir(u, v);
        let e1 = d.cross(ball.axis);
        let e1 = e1 / e1.norm();
        Self {
            q: ball.c + d * (ball.r * theta.cos()),
            e1,
            e2: d.cross(e1),
            rho: ball.r * theta.sin(),
            phi: (0.0, TAU),
            forward,
            pole_ends: false,
        }
    }

    /// The whole circle at angular radius `theta` through the north pole,
    /// its centre on the meridian `u`, from the pole round to the pole.
    fn through_the_pole(ball: Ball, u: f64, theta: f64, forward: bool) -> Self {
        let d = ball.dir(u, core::f64::consts::FRAC_PI_2 - theta);
        let e1 = (ball.axis - d * theta.cos()) / theta.sin();
        Self {
            e1,
            e2: d.cross(e1),
            pole_ends: true,
            ..Self::tilted(
                ball,
                (u, core::f64::consts::FRAC_PI_2 - theta),
                theta,
                forward,
            )
        }
    }

    /// The circle as an exact rational quadratic on `[0, 1]`, in its own
    /// parameter's direction, one segment per third of a turn or less,
    /// and at least [`ARC_SEGMENTS`], raised to degree [`ARC_DEGREE`].
    fn net(self) -> NurbsCurve3<f64> {
        let (a, b) = self.phi;
        #[allow(clippy::cast_precision_loss)]
        let least = ARC_SEGMENTS.with(std::cell::Cell::get) as f64;
        let segments = ((b - a).abs() / (TAU / 3.0)).ceil().max(least);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = segments as usize;
        let half = (b - a) / (2.0 * segments);
        let mut control = vec![self.at(a)];
        let mut weights = vec![1.0];
        let mut knots = vec![0.0; 3];
        for k in 0..n {
            #[allow(clippy::cast_precision_loss)]
            let s = a + (b - a) * (k as f64) / segments;
            let m = s + half;
            control
                .push(self.q + (self.e1 * m.cos() + self.e2 * m.sin()) * (self.rho / half.cos()));
            weights.push(half.cos());
            control.push(self.at(s + 2.0 * half));
            weights.push(1.0);
            if k + 1 < n {
                #[allow(clippy::cast_precision_loss)]
                knots.extend([(k + 1) as f64 / segments; 2]);
            }
        }
        knots.extend([1.0; 3]);
        let net = raised(
            net(knots, 2, control, weights),
            ARC_DEGREE.with(std::cell::Cell::get),
        );
        if !self.pole_ends {
            return net;
        }
        let [a, b] = BY_THE_POLE;
        net.refine_knots(&[a, b, 1.0 - b, 1.0 - a]).unwrap()
    }

    /// The arc's length.
    fn length(self) -> f64 {
        self.rho * (self.phi.1 - self.phi.0).abs()
    }

    /// `½∫(P − c)×P′` over the arc, traversal folded in, by composite
    /// Simpson on its own parametrization.
    fn vector_area(self, c: Point3<f64>) -> Vec3<f64> {
        let integrand = |phi: f64| {
            let p = self.at(phi) - c;
            let dp = (self.e2 * phi.cos() - self.e1 * phi.sin()) * self.rho;
            p.cross(dp) * 0.5
        };
        let (a, b) = self.phi;
        let n = 4096_u32;
        let h = (b - a) / f64::from(n);
        let mut sum = integrand(a) + integrand(b);
        for i in 1..n {
            let w = if i % 2 == 1 { 4.0 } else { 2.0 };
            sum = sum + integrand(a + h * f64::from(i)) * w;
        }
        let va = sum * (h / 3.0);
        if self.forward { va } else { -va }
    }
}

/// The quadratic `arc`, its knots each twice, as the same map at `degree`.
fn raised(arc: NurbsCurve3<f64>, degree: usize) -> NurbsCurve3<f64> {
    if degree == 2 {
        return arc;
    }
    let factor = vec![1.0; degree - 1];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for first in (0..arc.control().len() - 1).step_by(2) {
        let row = |of: &dyn Fn(usize) -> f64| {
            let row: Vec<f64> = (first..first + 3).map(of).collect();
            geom_core::spline::derivative::row_product(&row, &factor).unwrap()
        };
        let (p, w) = (arc.control(), arc.weights());
        let [x, y, z] = [
            row(&|i| p[i].x * w[i]),
            row(&|i| p[i].y * w[i]),
            row(&|i| p[i].z * w[i]),
        ];
        let w = row(&|i| w[i]);
        // A segment's first point is the last of the one before.
        for i in usize::from(first > 0)..=degree {
            control.push(Point3::new(x[i] / w[i], y[i] / w[i], z[i] / w[i]));
            weights.push(w[i]);
        }
    }
    let mut breaks = arc.knot_values().values().to_vec();
    breaks.dedup();
    let last = breaks.len() - 1;
    let knots = (breaks.iter().enumerate())
        .flat_map(|(i, &t)| vec![t; degree + usize::from(i == 0 || i == last)])
        .collect();
    net(knots, degree, control, weights)
}

/// One edge of a sphere fixture: its arc, its harmonic image where it
/// has one (a rim's or a meridian's), and whether it is swapped for its
/// exact net.
struct SphereEdge {
    arc: Arc,
    harmonic: Option<TrimEdgeQ>,
    swap: bool,
    /// An envelope the fixture states for an image standing off the true
    /// boundary, added to the certified one (`None`: the image is the
    /// boundary's own).
    env: Option<f64>,
}

fn rim(ball: Ball, level: f64, us: (f64, f64), forward: bool, swap: bool) -> SphereEdge {
    SphereEdge {
        arc: Arc::rim(ball, level, us, forward),
        harmonic: Some(harmonic(chan(0.0, 1.0), chan(level, 0.0), us, forward)),
        swap,
        env: None,
    }
}

fn meridian(ball: Ball, at: f64, vs: (f64, f64), forward: bool) -> SphereEdge {
    SphereEdge {
        arc: Arc::meridian(ball, at, vs, forward),
        harmonic: Some(harmonic(chan(at, 0.0), chan(0.0, 1.0), vs, forward)),
        swap: false,
        env: None,
    }
}

fn tilted(ball: Ball, at: (f64, f64), theta: f64, forward: bool) -> SphereEdge {
    SphereEdge {
        arc: Arc::tilted(ball, at, theta, forward),
        harmonic: None,
        swap: true,
        env: None,
    }
}

/// The face of `loops` on `ball` under the sense `outward`, its chart
/// term about `about`, its chart points under `name`: each swapped edge
/// projected, its carrier's vector area read by the lane's rule, the
/// rest of `A⃗` the fixture's own.
fn sphere_face(
    ball: Ball,
    outward: bool,
    loops: &[Vec<SphereEdge>],
    about: Point3<f64>,
    name: Name,
) -> Result<RotationalFaceQ, PropsError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let surface = ball.surface();
    let chart = RotationalChartQ::Sphere {
        radius: pt(ball.r),
        outward,
    };
    let lever = ball.c - about;
    let lever = [pt(lever.x), pt(lever.y), pt(lever.z)];
    let mut closed = Vec3::zero();
    let mut rationals = Vec::new();
    let mut ribbon = 0.0_f64;
    let mut terms = Vec::new();
    for edges in loops {
        let mut out = Vec::new();
        for e in edges {
            if !e.swap {
                closed = closed + e.arc.vector_area(ball.c);
                let mut h = e.harmonic.unwrap();
                if let Some(env) = e.env {
                    h.env = pt(env);
                    ribbon += env * e.arc.length();
                }
                out.push(EdgeTermQ::Harmonic(match name {
                    _ if name.twin() => TrimEdgeQ {
                        u: HarmChan {
                            c0: h.u.c0 + pt(PI),
                            ..h.u
                        },
                        v: HarmChan {
                            c0: pt(PI) - h.v.c0,
                            ca: -h.v.ca,
                            cb: -h.v.cb,
                            cl: -h.v.cl,
                        },
                        ..h
                    },
                    _ => h,
                }));
                continue;
            }
            let n = e.arc.net();
            let carrier = Curve3::Nurbs(std::sync::Arc::new(n.clone()));
            // A circle through a pole with no end stated there mints no
            // image, which a row reads as a refusal.
            let ends = crate::SingularEnds {
                start: e.arc.pole_ends,
                end: e.arc.pole_ends,
            };
            let image = crate::chart_pcurve_over_ends(&carrier, 0.0, 1.0, ends, &surface, band)
                .map_err(|_| PropsError::QuadratureUnsupported {
                    what: "the fixture's carrier mints no image on the sphere",
                })?;
            let env = PcurveCache::certify_projected(
                image.projected().unwrap().clone(),
                0.0,
                1.0,
                &carrier,
                &surface,
                band,
                Some(crate::FittedLane::<f64>::certified()),
            )
            .map_err(|_| PropsError::QuadratureUnsupported {
                what: "the fixture's image certifies no envelope",
            })?
            .certificate()
            .envelope
                + e.env.unwrap_or(0.0);
            let image = if name.twin() {
                image.map_affine(ChartMap::sphere_involution()).unwrap()
            } else {
                image
            };
            let image = match name {
                Name::Shifted { by, .. } => image
                    .map_affine(ChartMap {
                        u: AxisMap::identity(),
                        v: AxisMap::shift(by),
                    })
                    .unwrap(),
                Name::Own | Name::Twin => image,
            };
            let at = |t: f64| {
                let p = image.eval(t);
                (pt(p.x), pt(p.y))
            };
            out.push(EdgeTermQ::Projected(ProjectedEdgeQ::of_image(
                image.projected().unwrap(),
                chart,
                (pt(0.0), pt(1.0)),
                e.arc.forward,
                [at(0.0), at(1.0)],
                pt(env),
                pt,
            )?));
            let iv = Interval::from_certified;
            rationals.push(
                rational_edge_q(
                    &n.fixture_at(iv),
                    pt(0.0),
                    pt(1.0),
                    e.arc.forward,
                    Point3::new(iv(ball.c.x), iv(ball.c.y), iv(ball.c.z)),
                )
                .unwrap(),
            );
            ribbon += ribbon_of(&n, env);
        }
        terms.push(out);
    }
    let dot = |v: Vec3<f64>| lever[0] * pt(v.x) + lever[1] * pt(v.y) + lever[2] * pt(v.z);
    Ok(RotationalFaceQ {
        chart,
        chart_term: ChartTermQ {
            closed: dot(closed),
            lever,
            rationals,
            spirics: Vec::new(),
            ribbon,
        },
        loops: terms,
    })
}

/// `face` as its caller assembled it, before it was placed.
fn unplaced(face: RotationalFaceQ) -> UnplacedFaceQ {
    let ChartTermQ {
        rationals,
        spirics,
        ribbon,
        ..
    } = face.chart_term;
    UnplacedFaceQ::assembled(face.chart, rationals, spirics, ribbon, face.loops)
}

/// The lane's run over `loops`, its chart points under `name`.
fn sphere_run(
    ball: Ball,
    outward: bool,
    loops: &[Vec<SphereEdge>],
    about: Point3<f64>,
    name: Name,
) -> Result<FaceCutBounds, PropsError> {
    let band = Band::linear(Tol::witness()).unwrap();
    met(rotational_cut_face_rounds::<f64>(
        &sphere_face(ball, outward, loops, about, name)?,
        band,
        RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        &mut to_target(1e-9),
    ))
}

/// The face's closed forms about `about`: `s_f·r·|Ω| + (c − about)·A⃗`
/// and `|Ω|`, `A⃗` summed over every edge's arc.
fn sphere_truth(
    ball: Ball,
    outward: bool,
    loops: &[Vec<SphereEdge>],
    area: f64,
    about: Point3<f64>,
) -> (f64, f64) {
    let va = loops
        .iter()
        .flatten()
        .fold(Vec3::zero(), |va, e| va + e.arc.vector_area(ball.c));
    let s = if outward { 1.0 } else { -1.0 };
    (s * ball.r * area + (ball.c - about).dot(va), area)
}

/// The lane's enclosures of `loops` hold the face's closed forms, under
/// both names of its chart points.
fn sphere_holds(
    label: &str,
    ball: Ball,
    outward: bool,
    loops: &[Vec<SphereEdge>],
    area: f64,
    about: Point3<f64>,
) {
    let (flux, area) = sphere_truth(ball, outward, loops, area, about);
    for (which, name) in [("own", Name::Own), ("twin", Name::Twin)] {
        let got = sphere_run(ball, outward, loops, about, name)
            .unwrap_or_else(|e| panic!("{label} ({which}): the lane refused: {e:?}"));
        encloses(got.flux, flux, &format!("{label} ({which}) flux"));
        encloses(got.area, area, &format!("{label} ({which}) area"));
    }
}

/// The lane's enclosures of `images`, the edges as read, hold the closed
/// forms of the face `truth` bounds, under both names: where an image
/// stands off the true boundary within its stated envelope, only the
/// pads pay for the strip between, and the lane stops at the floor they
/// set rather than at the target.
fn standing_off_holds(
    label: &str,
    ball: Ball,
    outward: bool,
    images: &[Vec<SphereEdge>],
    truth: &[Vec<SphereEdge>],
    area: f64,
    about: Point3<f64>,
) {
    let (flux, area) = sphere_truth(ball, outward, truth, area, about);
    let band = Band::linear(Tol::witness()).unwrap();
    for (which, name) in [("own", Name::Own), ("twin", Name::Twin)] {
        let got = sphere_face(ball, outward, images, about, name)
            .and_then(|face| {
                rotational_cut_face_rounds::<f64>(
                    &face,
                    band,
                    RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                    &mut to_target(1e-9),
                )
            })
            .unwrap_or_else(|e| panic!("{label} ({which}): the lane refused: {e:?}"))
            .bounds;
        encloses(got.flux, flux, &format!("{label} ({which}) flux"));
        encloses(got.area, area, &format!("{label} ({which}) area"));
    }
}

/// The cap north of `level`, wound about the pole, its rim harmonic or
/// swapped.
fn north_cap(ball: Ball, level: f64, forward: bool, swap: bool) -> Vec<Vec<SphereEdge>> {
    vec![vec![rim(ball, level, (0.0, TAU), forward, swap)]]
}

/// **A face holding one pole, and its complement holding the other, in
/// both senses**: the cap north of a rim, harmonic and swapped. The loop
/// wound about the north pole bounds the cap on its left under the
/// outward normal and the southern rest under the inward one; reversed,
/// the inward normal's left is the cap again. Each holds its closed
/// form, the pole's term read off the winding with the sense.
#[test]
fn a_cap_holds_its_pole_in_either_sense() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let level = 0.4_f64;
    let cap = ball.cap(FRAC_PI_2 - level);
    for swap in [false, true] {
        for (label, forward, outward, area) in [
            ("the north cap", true, true, cap),
            (
                "the south rest, inward",
                true,
                false,
                ball.sphere_area() - cap,
            ),
            ("the north cap, inward", false, false, cap),
            ("the south rest", false, true, ball.sphere_area() - cap),
        ] {
            sphere_holds(
                &format!("{label} (swapped {swap})"),
                ball,
                outward,
                &north_cap(ball, level, forward, swap),
                area,
                about,
            );
        }
    }
}

/// **A face holding both poles**: the sphere less a tilted disc, the
/// disc's circle swapped (it has no harmonic image), in both senses, and
/// the disc itself, holding neither.
#[test]
fn the_sphere_less_a_tilted_disc_holds_both_poles() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let theta = 0.5;
    let disc = ball.cap(theta);
    for (label, forward, outward, area) in [
        (
            "the sphere less the disc",
            false,
            true,
            ball.sphere_area() - disc,
        ),
        ("the disc", true, true, disc),
        ("the disc, inward", false, false, disc),
        (
            "the sphere less the disc, inward",
            true,
            false,
            ball.sphere_area() - disc,
        ),
    ] {
        sphere_holds(
            label,
            ball,
            outward,
            &[vec![tilted(ball, (1.0, 0.2), theta, forward)]],
            area,
            about,
        );
    }
}

/// **The poles a face holds say which side of its loops it lies on**
/// ([`rotational_material_sign`]): the north cap's rim winds the axis
/// once, so a face holding one pole lies on the side it winds about it;
/// a tilted disc's circle winds nothing, so a face holding both poles or
/// neither lies on the side its chain's area says. Read as holding the
/// poles the other side holds, each reads the other side: what the face
/// would claim with its bit flipped.
#[test]
fn the_poles_a_face_holds_say_which_side_of_its_loops_it_lies_on() {
    use crate::props::MaterialSign::Encoded;
    use geom_core::Sign::{Negative, Positive};
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let band = Band::linear(Tol::witness()).unwrap();
    let side = |loops: &[Vec<SphereEdge>], poles: [bool; 2]| {
        let face = sphere_face(ball, true, loops, about, Name::Own).unwrap();
        rotational_material_sign::<f64>(unplaced(face), poles, band)
            .0
            .unwrap()
    };
    let cap = |forward| north_cap(ball, 0.4, forward, true);
    let disc = |forward| vec![vec![tilted(ball, (1.0, 0.2), 0.5, forward)]];
    let (north, south, both, neither) =
        ([true, false], [false, true], [true, true], [false, false]);
    for (label, loops, poles, want) in [
        ("the cap", cap(true), north, Encoded(Positive)),
        (
            "the cap holding the south pole",
            cap(true),
            south,
            Encoded(Negative),
        ),
        ("the rest", cap(false), south, Encoded(Positive)),
        (
            "the rest holding the north pole",
            cap(false),
            north,
            Encoded(Negative),
        ),
        (
            "the sphere less the disc",
            disc(false),
            both,
            Encoded(Positive),
        ),
        (
            "the sphere less the disc holding neither",
            disc(false),
            neither,
            Encoded(Negative),
        ),
        ("the disc", disc(true), neither, Encoded(Positive)),
        ("the disc holding both", disc(true), both, Encoded(Negative)),
    ] {
        assert_eq!(side(&loops, poles), want, "{label}");
    }
}

/// **A face entered for its side reads its flux and area as the face
/// entered for them does**, bit for bit, on either side of its loops and
/// about any point, and enters no edge again: the sphere less a tilted
/// disc (entered with round 0's terms), a north cap (entered without
/// them) and a zone with one closed-form rim (whose chart term has a
/// closed part), each against the same face built where it is placed.
#[test]
fn a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let band = Band::linear(Tol::witness()).unwrap();
    let bits = |run: Result<LaneRun, PropsError>| {
        let b = run.unwrap().bounds;
        [b.flux, b.area].map(|x| [certified_lo(x), certified_hi(x)].map(f64::to_bits))
    };
    for (label, poles, loops, round, other) in [
        (
            "less a disc",
            [true; 2],
            vec![vec![tilted(ball, (1.0, 0.2), 0.5, false)]],
            1,
            false,
        ),
        (
            "a north cap",
            [true, false],
            north_cap(ball, 0.4, true, true),
            0,
            false,
        ),
        (
            "a zone",
            [false; 2],
            vec![
                vec![rim(ball, -0.3, (0.0, TAU), true, true)],
                vec![rim(ball, 0.5, (0.0, TAU), false, false)],
            ],
            0,
            // Read against the normal a zone's second rim is a ring wound
            // with its face, which the lane refuses.
            true,
        ),
    ] {
        let face = sphere_face(ball, true, &loops, ball.c, Name::Own).unwrap();
        let (_, entered) = rotational_material_sign::<f64>(unplaced(face), poles, band);
        let entered = entered.unwrap();
        for (outward, about, rounds) in [
            (true, ball.c, 0..=0),
            (other, Point3::new(0.1, 0.5, -0.2), 0..=round),
        ] {
            let built = sphere_face(ball, outward, &loops, about, Name::Own).unwrap();
            let at = ChartPlaceQ {
                closed: built.chart_term.closed,
                lever: built.chart_term.lever,
            };
            for round in rounds {
                let window = RoundWindow::at(round);
                let (kept, work) = lane_work_by(|| {
                    entered.rounds::<f64>(outward, at, band, window, &mut |_, _| Ok(false))
                });
                assert_eq!(work.entered, 0, "{label}: edges entered again");
                assert_eq!(
                    bits(kept),
                    bits(rotational_cut_face_rounds::<f64>(
                        &built,
                        band,
                        window,
                        &mut |_, _| Ok(false),
                    )),
                    "{label}, outward {outward}, about {about:?}, round {round}"
                );
            }
        }
    }
}

/// **Rings**: a zone between two rims, either swapped (its loops wind
/// the axis once each way, and it holds neither pole), and the sphere
/// less the north cap and a tilted disc (a pole held, the face's two
/// holes read against it).
#[test]
fn rings_on_a_sphere_hold_their_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let (low, high) = (-0.3_f64, 0.5_f64);
    let zone = TAU * ball.r * ball.r * (high.sin() - low.sin());
    for (label, swap) in [("bottom", [true, false]), ("top", [false, true])] {
        sphere_holds(
            &format!("a zone, its {label} rim swapped"),
            ball,
            true,
            &[
                vec![rim(ball, low, (0.0, TAU), true, swap[0])],
                vec![rim(ball, high, (0.0, TAU), false, swap[1])],
            ],
            zone,
            about,
        );
    }
    let theta = 0.3;
    let area = ball.sphere_area() - ball.cap(FRAC_PI_2 - high) - ball.cap(theta);
    sphere_holds(
        "the sphere less the north cap and a disc",
        ball,
        true,
        &[
            vec![rim(ball, high, (0.0, TAU), false, true)],
            vec![tilted(ball, (2.0, -0.4), theta, false)],
        ],
        area,
        about,
    );
}

/// **A chord loop that winds**: the north cap's rim as three swapped
/// arcs of a third of a turn, beside the cap with one harmonic third.
#[test]
fn a_cap_bounded_by_three_chords_winds_once() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let level = 0.4_f64;
    let cap = ball.cap(FRAC_PI_2 - level);
    let third = |k: f64| (k * TAU / 3.0, (k + 1.0) * TAU / 3.0);
    for (label, harmonic_third) in [("three chords", None), ("two chords", Some(1))] {
        let loop_: Vec<SphereEdge> = (0..3)
            .map(|k| {
                rim(
                    ball,
                    level,
                    third(f64::from(k)),
                    true,
                    harmonic_third != Some(k),
                )
            })
            .collect();
        sphere_holds(label, ball, true, &[loop_], cap, about);
    }
}

/// **A pole on the loop**: the cap north of a rim between two meridians
/// meeting at the pole, its rim swapped, where the junction at the pole
/// is the chart's pole edge; and a lune from pole to pole holding a
/// tilted disc as a ring.
#[test]
fn a_pole_on_the_loop_reads_its_corner() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let (level, a) = (0.4_f64, 1.3_f64);
    sphere_holds(
        "a cap's sector",
        ball,
        true,
        &[vec![
            rim(ball, level, (0.0, a), true, true),
            meridian(ball, a, (level, FRAC_PI_2), true),
            meridian(ball, 0.0, (level, FRAC_PI_2), false),
        ]],
        a * ball.r * ball.r * (1.0 - level.sin()),
        about,
    );
    let theta = 0.2;
    sphere_holds(
        "a lune holding a disc",
        ball,
        true,
        &[
            vec![
                meridian(ball, PI / 2.0, (-FRAC_PI_2, FRAC_PI_2), true),
                meridian(ball, -PI / 2.0, (-FRAC_PI_2, FRAC_PI_2), false),
            ],
            vec![tilted(ball, (0.0, 0.1), theta, false)],
        ],
        2.0 * PI * ball.r * ball.r - ball.cap(theta),
        about,
    );
}

/// **A sphere `1e3` out**, its flux about the world origin: a cap and
/// the sphere less a disc.
#[test]
fn a_sphere_far_out_holds_its_closed_forms() {
    let ball = Ball::tilted(Point3::new(1e3, -1e3, 5e2), 0.7);
    let level = 0.4_f64;
    sphere_holds(
        "the north cap, far out",
        ball,
        true,
        &north_cap(ball, level, true, true),
        ball.cap(FRAC_PI_2 - level),
        Point3::origin(),
    );
    sphere_holds(
        "the sphere less a disc, far out",
        ball,
        true,
        &[vec![tilted(ball, (1.0, 0.2), 0.5, false)]],
        ball.sphere_area() - ball.cap(0.5),
        Point3::origin(),
    );
}

/// **A circle passing close by a pole**: the sphere less a disc whose
/// circle passes `0.02` rad from the north pole, where its azimuth turns
/// fast, and the disc itself.
#[test]
fn a_disc_beside_the_pole_holds_its_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let theta = 0.4;
    let at = (0.7, FRAC_PI_2 - theta - 0.02);
    sphere_holds(
        "the sphere less a disc beside the pole",
        ball,
        true,
        &[vec![tilted(ball, at, theta, false)]],
        ball.sphere_area() - ball.cap(theta),
        about,
    );
    sphere_holds(
        "a disc beside the pole",
        ball,
        true,
        &[vec![tilted(ball, at, theta, true)]],
        ball.cap(theta),
        about,
    );
}

/// **What the sphere's arm refuses**: an image whose deck level names no
/// latitude, a harmonic image that is neither a rim nor a meridian, and
/// a ring wound with its face (a zone whose top rim winds as its bottom
/// does).
#[test]
fn the_spheres_arm_refuses_what_it_cannot_read() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let refused = |got: Result<FaceCutBounds, PropsError>| match got {
        Err(PropsError::QuadratureUnsupported { what }) => what,
        other => panic!("expected a typed refusal, got {other:?}"),
    };
    for twin in [false, true] {
        let name = if twin { Name::Twin } else { Name::Own };
        // A level offset a deck's composition could not round to, near the
        // tolerance and far past it (`latitude_name`).
        for by in [0.3, 1e-3, 1e-9] {
            let what = refused(sphere_run(
                ball,
                true,
                &north_cap(ball, 0.4, true, true),
                about,
                Name::Shifted { twin, by },
            ));
            assert!(
                what.contains("not a name of the latitude"),
                "a level shifted by {by} (twin {twin}): {what}"
            );
        }
        let slanted = SphereEdge {
            arc: Arc::rim(ball, 0.4, (0.0, TAU), true),
            harmonic: Some(harmonic(chan(0.0, 1.0), chan(0.4, 0.01), (0.0, TAU), true)),
            swap: false,
            env: None,
        };
        let what = refused(sphere_run(ball, true, &[vec![slanted]], about, name));
        assert!(
            what.contains("neither a rim nor a meridian"),
            "twin {twin}: {what}"
        );
        let got = sphere_run(
            ball,
            true,
            &[
                vec![rim(ball, -0.3, (0.0, TAU), true, true)],
                vec![rim(ball, 0.5, (0.0, TAU), true, false)],
            ],
            about,
            name,
        );
        assert!(
            matches!(got, Err(PropsError::RingWoundWithFace)),
            "a ring wound with its face (twin {twin}): {got:?}"
        );
    }
}

/// **An open junction refuses under both names**: a cap sector whose rim
/// stops `0.3` rad short of its second meridian, about `0.19` m at its
/// latitude. Under the twin the latitude's cosine is negative, so the
/// azimuth lever's magnitude is what keeps the gap from reading closed.
#[test]
fn an_open_junction_refuses_under_both_names() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let level = 0.4_f64;
    let loops = [vec![
        rim(ball, level, (0.0, 2.0), true, false),
        meridian(ball, 2.3, (level, FRAC_PI_2), true),
        meridian(ball, 0.0, (level, FRAC_PI_2), false),
    ]];
    for (which, name) in [("own", Name::Own), ("twin", Name::Twin)] {
        let got = sphere_run(ball, true, &loops, about, name);
        assert!(
            matches!(got, Err(PropsError::ChartLoopOpen)),
            "{which}: an open loop: {got:?}"
        );
    }
}

/// **Meridians standing off the true lune are paid for by the map
/// residual, at the chart's level lever**: a lune of `1` rad on a sphere
/// of radius `2` read through meridian images `α` outside it, each within
/// its stated envelope `r·α` of the true one. The images' lune is `4αr²`
/// larger; the residual pays `2·πr·rα`, at the meridians' metric length
/// `πr`, which the level lever meters (read at `1` it pays `2π·rα`, short
/// of the excess).
#[test]
fn a_lune_whose_meridians_stand_off_holds_its_closed_form() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 2.0);
    let about = Point3::new(0.1, 0.5, -0.2);
    let (a, alpha) = (1.0, 1e-3);
    let lune = |lo: f64, hi: f64, env: Option<f64>| {
        vec![vec![
            SphereEdge {
                env,
                ..meridian(ball, hi, (-FRAC_PI_2, FRAC_PI_2), true)
            },
            SphereEdge {
                env,
                ..meridian(ball, lo, (-FRAC_PI_2, FRAC_PI_2), false)
            },
        ]]
    };
    standing_off_holds(
        "a lune read through meridians standing off it",
        ball,
        true,
        &lune(-alpha, a + alpha, Some(ball.r * alpha * (1.0 + 1e-9))),
        &lune(0.0, a, None),
        2.0 * a * ball.r * ball.r,
        about,
    );
}

/// **A carrier standing off its circle, far out, is paid for by the map
/// residual and the chart term's pad**: the sphere of radius `1.3`,
/// `1e3` out, less a disc of angular radius `θ`, read through the circle
/// at `θ + δ`, an exact rational quadratic on the sphere whose image is
/// itself, within its stated envelope `r·δ` of the true circle. Its face
/// is smaller by about `2πr²·sin θ·δ`, which the residual pays at the
/// image's metric length (the projected speed bound's), and its vector
/// area off by the ribbon, which the chart term's pad pays at the lever
/// to the world origin.
#[test]
fn a_circle_standing_off_its_carrier_far_out_holds_its_closed_form() {
    let ball = Ball::tilted(Point3::new(1e3, -1e3, 5e2), 1.3);
    let (theta, delta) = (0.5_f64, 1e-5);
    let image = SphereEdge {
        env: Some(ball.r * delta * (1.0 + 1e-9)),
        ..tilted(ball, (1.0, 0.2), theta + delta, false)
    };
    standing_off_holds(
        "the sphere less a disc, its circle standing off",
        ball,
        true,
        &[vec![image]],
        &[vec![tilted(ball, (1.0, 0.2), theta, false)]],
        ball.sphere_area() - ball.cap(theta),
        Point3::origin(),
    );
}

/// Holds its closed forms under both names, or refuses typed, never a
/// wrong enclosure; whether it held under both.
fn holds_or_refuses(
    label: &str,
    ball: Ball,
    outward: bool,
    loops: &[Vec<SphereEdge>],
    area: f64,
    about: Point3<f64>,
) -> bool {
    let (flux, area) = sphere_truth(ball, outward, loops, area, about);
    let band = Band::linear(Tol::witness()).unwrap();
    let mut held = true;
    for (which, name) in [("own", Name::Own), ("twin", Name::Twin)] {
        let run = sphere_face(ball, outward, loops, about, name).and_then(|f| {
            rotational_cut_face_rounds::<f64>(
                &f,
                band,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                &mut to_target(1e-9),
            )
        });
        match run {
            Ok(got) => {
                encloses(got.bounds.flux, flux, &format!("{label} ({which}) flux"));
                encloses(got.bounds.area, area, &format!("{label} ({which}) area"));
            }
            Err(e) => {
                println!("{label} ({which}): refused {e:?}");
                held = false;
            }
        }
    }
    held
}

/// **A hemisphere exactly**, the rim at the equator where `sin v = 0`, in
/// every sense and traversal, harmonic and swapped; and a tilted one.
#[test]
fn a_hemisphere_exactly_holds_its_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let half = 0.5 * ball.sphere_area();
    for swap in [false, true] {
        for (forward, outward) in [(true, true), (true, false), (false, false), (false, true)] {
            assert!(holds_or_refuses(
                &format!("hemisphere forward {forward} outward {outward} swapped {swap}"),
                ball,
                outward,
                &north_cap(ball, 0.0, forward, swap),
                half,
                about,
            ));
        }
    }
    assert!(holds_or_refuses(
        "a tilted hemisphere",
        ball,
        true,
        &[vec![tilted(ball, (1.0, 0.2), FRAC_PI_2, true)]],
        half,
        about,
    ));
}

/// **A cap sector and a lune wider than a half turn at the pole**, where
/// the closure takes a whole turn off the pole junction, and exactly a
/// half turn; each with its complement under the inward sense.
#[test]
fn pole_angles_past_a_half_turn_hold_their_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let level = 0.4_f64;
    for a in [2.0, PI, 3.5, 4.5, 6.0, TAU - 1e-3] {
        for swap in [true, false] {
            let loops = [vec![
                rim(ball, level, (0.0, a), true, swap),
                meridian(ball, a, (level, FRAC_PI_2), true),
                meridian(ball, 0.0, (level, FRAC_PI_2), false),
            ]];
            let area = a * ball.r * ball.r * (1.0 - level.sin());
            assert!(holds_or_refuses(
                &format!("sector {a} swapped {swap}"),
                ball,
                true,
                &loops,
                area,
                about
            ));
            assert!(holds_or_refuses(
                &format!("sector {a} swapped {swap}, its complement inward"),
                ball,
                false,
                &loops,
                ball.sphere_area() - area,
                about,
            ));
        }
        let lune = [vec![
            meridian(ball, a, (-FRAC_PI_2, FRAC_PI_2), true),
            meridian(ball, 0.0, (-FRAC_PI_2, FRAC_PI_2), false),
        ]];
        let area = 2.0 * a * ball.r * ball.r;
        assert!(holds_or_refuses(
            &format!("lune {a}"),
            ball,
            true,
            &lune,
            area,
            about
        ));
        assert!(holds_or_refuses(
            &format!("lune {a}, its complement inward"),
            ball,
            false,
            &lune,
            ball.sphere_area() - area,
            about,
        ));
    }
}

/// **Near nothing and near the whole sphere**: tiny discs, the sphere
/// less each, a tiny polar cap's complement, and a disc of radius near
/// `π`. Each holds or refuses typed, never a wrong enclosure.
#[test]
fn tiny_and_near_full_faces_hold_or_refuse() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    for theta in [1e-2, 1e-3, 1e-4] {
        let disc = ball.cap(theta);
        let full = ball.sphere_area();
        holds_or_refuses(
            &format!("disc {theta}"),
            ball,
            true,
            &[vec![tilted(ball, (1.0, 0.2), theta, true)]],
            disc,
            about,
        );
        holds_or_refuses(
            &format!("sphere less disc {theta}"),
            ball,
            true,
            &[vec![tilted(ball, (1.0, 0.2), theta, false)]],
            full - disc,
            about,
        );
        holds_or_refuses(
            &format!("sphere less disc {theta}, inward"),
            ball,
            false,
            &[vec![tilted(ball, (1.0, 0.2), theta, true)]],
            full - disc,
            about,
        );
        holds_or_refuses(
            &format!("sphere less a polar cap {theta}"),
            ball,
            true,
            &north_cap(ball, FRAC_PI_2 - theta, false, true),
            full - disc,
            about,
        );
    }
    holds_or_refuses(
        "a disc of radius π − 1e-3",
        ball,
        true,
        &[vec![tilted(ball, (1.0, 0.2), PI - 1e-3, true)]],
        ball.cap(PI - 1e-3),
        about,
    );
}

/// **A face of one loop is first read at the round that decides its side**:
/// round 0 leaves a small disc's area, or the area outside the loop round
/// everything but it, straddling the band, and says so; the first reading
/// ([`RoundWindow::first_enclosure`]) goes on until it is decided, no
/// further, and holds the closed form.
#[test]
fn a_one_loop_face_is_first_read_where_its_side_is_decided() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let band = Band::linear(Tol::witness()).unwrap();
    // A disc whose mean width is within the band is a sliver at any round.
    let clear = |t: &f64| t * ball.r > 1e3 * band.zero();
    for theta in [1e-2, 1e-3, 1e-4].into_iter().filter(clear) {
        for (whole, along) in [(false, true), (true, false)] {
            let area = if whole {
                ball.sphere_area() - ball.cap(theta)
            } else {
                ball.cap(theta)
            };
            let loops = [vec![tilted(ball, (1.0, 0.2), theta, along)]];
            let face = sphere_face(ball, true, &loops, about, Name::Own).unwrap();
            let read = |window| {
                rotational_cut_face_rounds::<f64>(&face, band, window, &mut |_, _| Ok(false))
            };
            let label = format!("disc {theta}, its outside {whole}");
            let at0 = read(RoundWindow::at(0));
            assert!(
                matches!(&at0, Err(PropsError::Escalated { cause, .. })
                    if super::super::super::run::refinable(cause)),
                "{label}: round 0 leaves the side undecided: {at0:?}"
            );
            let first = read(RoundWindow::first_enclosure()).unwrap();
            assert!(first.rounds > 1, "{label}: {first:?}");
            encloses(first.bounds.area, area, &label);
            let before = read(RoundWindow::at(first.rounds - 2));
            assert!(
                matches!(&before, Err(PropsError::Escalated { cause, .. })
                    if super::super::super::run::refinable(cause)),
                "{label}: a round before, still undecided: {before:?}"
            );
        }
    }
}

/// **A true hole is never called wound with its face**, at any round: a cap
/// with one small hole at many places, whose hole's own whole number of spheres
/// a wide first round leaves open. Each round alone holds the closed form or
/// says that it is undecided, and the first reading holds it.
///
/// Red where the face's area is read at the count that the midpoint takes
/// before that count is decided.
#[test]
fn a_true_hole_is_never_called_wound_with_its_face() {
    let band = Band::linear(Tol::witness()).unwrap();
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 1.0);
    let mut undecided = 0;
    for i in 0..60_u32 {
        // Places spread by the golden turn.
        let along = |k: f64| (f64::from(i) * k).fract();
        let at = (TAU * along(0.618_034), -1.0 + 2.0 * along(0.754_878));
        // No hole so small that its winding is in band at a coarse ε.
        let small = [0.12_f64, 0.05, 0.02, 1e-2, 1e-3][i as usize % 5].max(1e4 * band.zero());
        let aside = |k: f64| 0.4 * along(k) - 0.2;
        let hole = (at.0 + aside(0.569_840), at.1 + aside(0.414_214));
        let outward = i % 2 == 0;
        let loops = [
            vec![tilted(ball, at, 0.9, outward)],
            vec![tilted(ball, hole, small, !outward)],
        ];
        let face = sphere_face(ball, outward, &loops, ball.c, Name::Own).unwrap();
        let area = ball.cap(0.9) - ball.cap(small);
        let read =
            |window| rotational_cut_face_rounds::<f64>(&face, band, window, &mut |_, _| Ok(false));
        let label = format!("{i}: a hole of {small} at {hole:?} in the cap at {at:?}");
        for round in 0..4 {
            match read(RoundWindow::at(round)) {
                Ok(run) => encloses(run.bounds.area, area, &label),
                Err(PropsError::Escalated { cause, .. })
                    if super::super::super::run::refinable(&cause) =>
                {
                    undecided += 1;
                }
                Err(other) => panic!("{label}, round {round}: {other:?}"),
            }
        }
        encloses(
            read(RoundWindow::first_enclosure()).unwrap().bounds.area,
            area,
            &label,
        );
    }
    assert!(undecided > 0, "fixture: a round leaves some hole undecided");
}

/// **A circle grazing a pole ever closer, and through it**: holds or
/// refuses typed, never guesses.
#[test]
fn a_circle_grazing_the_pole_holds_or_refuses() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let theta = 0.4;
    for miss in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-9, 0.0, -1e-6, -1e-5, -1e-3] {
        let at = (0.7, FRAC_PI_2 - theta - miss);
        holds_or_refuses(
            &format!("disc missing the pole by {miss}"),
            ball,
            true,
            &[vec![tilted(ball, at, theta, true)]],
            ball.cap(theta),
            about,
        );
        holds_or_refuses(
            &format!("sphere less that disc ({miss})"),
            ball,
            true,
            &[vec![tilted(ball, at, theta, false)]],
            ball.sphere_area() - ball.cap(theta),
            about,
        );
    }
}

/// **Two holes**: the sphere less two discs, and a zone less a disc.
#[test]
fn two_holes_hold_their_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let (t1, t2) = (0.3, 0.25);
    assert!(holds_or_refuses(
        "sphere less two discs",
        ball,
        true,
        &[
            vec![tilted(ball, (1.0, 0.2), t1, false)],
            vec![tilted(ball, (4.0, -0.5), t2, false)]
        ],
        ball.sphere_area() - ball.cap(t1) - ball.cap(t2),
        about,
    ));
    let (low, high) = (-0.6_f64, 0.7_f64);
    let zone = TAU * ball.r * ball.r * (high.sin() - low.sin());
    assert!(holds_or_refuses(
        "zone less a disc",
        ball,
        true,
        &[
            vec![rim(ball, low, (0.0, TAU), true, true)],
            vec![rim(ball, high, (0.0, TAU), false, true)],
            vec![tilted(ball, (2.0, 0.0), 0.2, false)],
        ],
        zone - ball.cap(0.2),
        about,
    ));
}

/// **A flipped sense bit certifies the complement**: the north cap's
/// loop under the inward sense is the southern rest, a valid face of its
/// own, which the lane cannot tell from a cap whose bit was flipped (the
/// body's tier 3 refuses the flip off the poles the face holds,
/// [`rotational_material_sign`]).
#[test]
fn a_flipped_bit_reads_the_complement() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let level = 0.4_f64;
    let cap = ball.cap(FRAC_PI_2 - level);
    let got = sphere_run(
        ball,
        false,
        &north_cap(ball, level, true, true),
        Point3::new(0.1, 0.5, -0.2),
        Name::Own,
    )
    .unwrap_or_else(|e| panic!("the flipped cap measures: {e:?}"));
    encloses(got.area, ball.sphere_area() - cap, "the complement's area");
}

/// **The projected image's metric length is what the map residual pays
/// at**: the cap north of a rim `0.02` rad above the equator, read
/// through the swapped rim at that latitude standing for the true rim
/// `δ` above it, within its stated envelope `r·δ`. The rim's cross
/// product `p × p′` lies near the axis there, so the speed bound reads
/// close to the true speed, and the strip between the two rims, about
/// `L·r·δ`, is paid only at the image's length; read at half the speed
/// bound the residual falls short.
#[test]
fn a_rim_standing_off_its_circle_is_paid_at_its_length() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 1.3);
    let about = Point3::new(0.1, 0.5, -0.2);
    let (level, delta) = (0.02_f64, 1e-4);
    let image = SphereEdge {
        env: Some(ball.r * delta * (1.0 + 1e-9)),
        ..rim(ball, level, (0.0, TAU), true, true)
    };
    standing_off_holds(
        "the cap read through a rim below its own",
        ball,
        true,
        &[vec![image]],
        &north_cap(ball, level + delta, true, true),
        ball.cap(FRAC_PI_2 - level - delta),
        about,
    );
}

thread_local! {
    /// The fewest segments an arc's net is written in ([`Arc::net`]), so
    /// a row can put the same circle on a net of many spans. One unless a
    /// row sets it, on its own thread, and sets it back.
    static ARC_SEGMENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
    /// The degree an arc's net is raised to ([`raised`]): two unless a row
    /// sets it, as [`ARC_SEGMENTS`] is set.
    static ARC_DEGREE: std::cell::Cell<usize> = const { std::cell::Cell::new(2) };
}

/// `run` with every arc's net raised to `degree`.
fn with_arc_degree<R>(degree: usize, run: impl FnOnce() -> R) -> R {
    ARC_DEGREE.with(|c| c.set(degree));
    let out = run();
    ARC_DEGREE.with(|c| c.set(2));
    out
}

/// `run` with every arc's net written in at least `segments`.
fn with_arc_segments<R>(segments: usize, run: impl FnOnce() -> R) -> R {
    ARC_SEGMENTS.with(|c| c.set(segments));
    let out = run();
    ARC_SEGMENTS.with(|c| c.set(1));
    out
}

/// **A disc by the pole measures at every round, on one span or many**:
/// the cap circle missing the pole by `1e-3` and by `0.02`, on its own
/// net and on 16 and 64 spans (most of them short, those by the pole
/// turning fast), each of rounds 0 to 2 taken whatever its width but
/// through the face-extent gate, under both names, and to the target;
/// the face and its complement.
#[test]
fn a_disc_by_the_pole_measures_at_every_round_on_one_span_or_many() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    let theta = 0.4;
    let band = Band::linear(Tol::witness()).unwrap();
    for segments in [1, 16, 64] {
        for miss in [0.02, 1e-3] {
            let at = (0.7, FRAC_PI_2 - theta - miss);
            for (inside, area) in [
                (true, ball.cap(theta)),
                (false, ball.sphere_area() - ball.cap(theta)),
            ] {
                let tag = format!("{segments} segments, miss {miss}, inside {inside}");
                let loops = [vec![tilted(ball, at, theta, inside)]];
                let (flux, truth) = sphere_truth(ball, true, &loops, area, about);
                let held = with_arc_segments(segments, || {
                    for name in [Name::Own, Name::Twin] {
                        for round in 0..3 {
                            let what = format!("{tag}, twin {}, round {round}", name.twin());
                            let got = sphere_face(ball, true, &loops, about, name)
                                .and_then(|f| {
                                    rotational_cut_face_rounds::<f64>(
                                        &f,
                                        band,
                                        RoundWindow::at(round),
                                        &mut to_target(1e6),
                                    )
                                })
                                .unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
                            encloses(got.bounds.flux, flux, &format!("{what}: flux"));
                            encloses(got.bounds.area, truth, &format!("{what}: area"));
                        }
                    }
                    holds_or_refuses(&tag, ball, true, &loops, area, about)
                });
                assert!(held, "{tag}: measures to the target");
            }
        }
    }
}

/// **A disc whose circle ends on the pole holds its closed forms**: the
/// circle through the north pole, from the pole round to the pole, its
/// net refined toward it as a marched section's is, with those ends
/// stated; the disc and its complement, a small disc and one past the
/// equator, in either sense, under both names.
/// On the circle's own quadratic, and at the degrees where the span is read
/// as Bernstein rows and its reduced radial, a degree lower, as power forms
/// (12), and where both are rows (14).
///
/// Red where the azimuth's rate reads the carrier's own radial at a pole
/// end (its turn reads no enclosure), and where the span past an end span
/// is read in equal pieces: it runs from `10⁻⁶` of the edge out to `10⁻²`
/// ([`crate::props::rational_rim::RationalEdgeQ::graded_off_the_axis`]).
#[test]
fn a_disc_whose_circle_ends_on_the_pole_holds_its_closed_forms() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    for theta in [0.4, 1.9] {
        for (inside, area) in [
            (true, ball.cap(theta)),
            (false, ball.sphere_area() - ball.cap(theta)),
        ] {
            let edge = || SphereEdge {
                arc: Arc::through_the_pole(ball, 0.7, theta, inside),
                harmonic: None,
                swap: true,
                env: None,
            };
            for degree in [2, 12, 14] {
                with_arc_degree(degree, || {
                    sphere_holds(
                        &format!("degree {degree}, radius {theta}, inside {inside}"),
                        ball,
                        true,
                        &[vec![edge()]],
                        area,
                        about,
                    );
                });
            }
        }
    }
}

/// **A disc by the pole reads its area closely at round 0**, which a caller
/// that reads one round takes the area's side from: to a fiftieth of it, the
/// disc missing the pole by `1e-3` and by `1e-4` on quadratic nets of 1, 64
/// and 512 spans, and on one of degree 14, whose spans are read as Bernstein
/// rows.
///
/// Red where only the spans that move furthest against their distance from
/// the pole are cut: a net of short spans keeps those just under that share,
/// and reads the area to an eighth of it or worse
/// ([`crate::props::rational_rim::RationalEdgeQ::graded_off_the_axis`]).
#[test]
fn a_disc_by_the_pole_reads_its_area_closely_at_round_0() {
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let theta = 0.4;
    let band = Band::linear(Tol::witness()).unwrap();
    for (degree, segments) in [(2, 1), (2, 64), (2, 512), (14, 1)] {
        for miss in [1e-3, 1e-4] {
            let what = format!("degree {degree}, {segments} segments, miss {miss}");
            let loops = [vec![tilted(
                ball,
                (0.7, FRAC_PI_2 - theta - miss),
                theta,
                true,
            )]];
            let read = with_arc_degree(degree, || {
                with_arc_segments(segments, || {
                    sphere_face(ball, true, &loops, ball.c, Name::Own).and_then(|f| {
                        rotational_cut_face_rounds::<f64>(
                            &f,
                            band,
                            RoundWindow::at(0),
                            &mut to_target(1e6),
                        )
                    })
                })
            });
            let area = read.unwrap_or_else(|e| panic!("{what}: {e:?}")).bounds.area;
            encloses(area, ball.cap(theta), &what);
            assert!(
                area.width() <= 0.02 * ball.cap(theta),
                "{what}: the area's width {}",
                area.width()
            );
        }
    }
}

#[path = "sphere/review_11587.rs"]
mod review_11587;
