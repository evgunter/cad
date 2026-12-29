//! **One region per face, off the plane** (tier 3; `topo::one_region`),
//! from an outside consumer's seat: each body is a solid of revolution
//! built by `revolve`, with windows planted on its curved wall through
//! the public Euler doors (`mev`, `mef`, `kemr`). A window's plug face,
//! or the pocket behind it ([`plant_pocket`]), keeps the shell closed, so
//! the only thing wrong with a misplaced one is where its ring lies, and no
//! other check sees it: the hole's area is subtracted from a face it is not
//! in.
//!
//! Every row is a pair: the window placed in the face validates, and the
//! same window placed off it refuses `CycleOffFaceSide` on that face. The
//! sphere and torus rows run at `f64` and again at the certified
//! `Interval`, from the same `f64` frame, since a reading the doors settle
//! at one scalar can stay in band at the other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Bounds, Decide, Point2, Point3, Real, SpanLocate, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::AtRestPolicy;
use topo::LeafBody as _;
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey, HalfEdgeKey, LoopBoundary, ValidationError};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds at: `f64`, and the certified `Interval`.
pub(crate) trait Scalar:
    Decide + AtRestPolicy + SpanLocate + Bounds + core::fmt::Debug
{
}
impl<T: Decide + AtRestPolicy + SpanLocate + Bounds + core::fmt::Debug> Scalar for T {}

pub(crate) fn pt<T: Real>(p: Point3<f64>) -> Point3<T> {
    p.map(T::from_f64)
}

fn vc<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    v.map(T::from_f64)
}

/// The loop `(x, y, bulge)` of the `xy` sketch plane revolved a full turn
/// about `y`, at `T`.
pub(crate) fn revolved<T: Scalar>(pts: &[(f64, f64, f64)]) -> Body<T> {
    let meridian = bulge_loop(
        pts.iter()
            .map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b)))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![meridian])
        .validate(tol())
        .expect("the meridian profile");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(T::zero(), T::zero()),
            dir: Vec2::new(T::zero(), T::one()),
        },
        Revolution::Full,
        tol(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// A polygon of the `xy` sketch plane revolved a full turn about `y`.
pub(crate) fn revolved_polygon(pts: &[(f64, f64)]) -> Body<f64> {
    revolved(&pts.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>())
}

/// The unit ball: the half-disc right of `y` revolved about it.
pub(crate) fn revolved_disc<T: Scalar>() -> Body<T> {
    revolved(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)])
}

/// The donut: the unit disc about `(2, 0)` revolved about `y`.
pub(crate) fn donut<T: Scalar>() -> Body<T> {
    revolved(&[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)])
}

/// A surface of revolution's frame, and its point at azimuth `u` and
/// meridian parameter `s`: a cylinder's height, a cone's slant, a
/// sphere's angle from its south pole, a torus's tube angle from the
/// middle of the face ([`wall`]), so that on every kind `s` runs along
/// the meridian one way and the window's corners turn one way.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    origin: Point3<f64>,
    axis: Vec3<f64>,
    e1: Vec3<f64>,
    kind: Kind,
    /// Added to every `s`: the tube angle of the torus face's middle.
    shift: f64,
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Cylinder { radius: f64 },
    Cone { slope: geom::ConeSlope<f64> },
    Sphere { radius: f64 },
    Torus { major: f64, minor: f64 },
}

impl Frame {
    fn of(surface: &Surface<f64>) -> Self {
        let (origin, axis, e1, kind) = match *surface {
            Surface::Cylinder { frame, radius } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                (
                    origin,
                    axis,
                    u_ref,
                    Kind::Cylinder {
                        radius: radius.get(),
                    },
                )
            }
            Surface::Cone(cone) => {
                let slope = cone.slope();
                let (apex, axis, u_ref) = (cone.apex(), cone.axis(), cone.u_ref());
                (apex, axis, u_ref, Kind::Cone { slope })
            }
            Surface::Sphere { frame, radius } => {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                (
                    center,
                    axis,
                    u_ref,
                    Kind::Sphere {
                        radius: radius.get(),
                    },
                )
            }
            // A spindle sheet's chart is the torus's with `R` signed.
            Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
                let (major_radius, minor_radius) = surface.revolved_radii();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                (
                    center,
                    axis,
                    u_ref,
                    Kind::Torus {
                        major: major_radius,
                        minor: minor_radius,
                    },
                )
            }
            _ => panic!("a surface of revolution"),
        };
        Self {
            origin,
            axis,
            e1,
            kind,
            shift: 0.0,
        }
    }

    fn radial(&self, u: f64) -> Vec3<f64> {
        let e2 = self.axis.cross(self.e1);
        self.e1 * u.cos() + e2 * u.sin()
    }

    /// The parallel at `s`: its height along the axis and its radius.
    fn parallel(&self, s: f64) -> (f64, f64) {
        let s = s + self.shift;
        match self.kind {
            Kind::Cylinder { radius } => (s, radius),
            Kind::Cone { slope } => (s * slope.cos(), s * slope.sin()),
            Kind::Sphere { radius } => (-radius * s.cos(), radius * s.sin()),
            Kind::Torus { major, minor } => (minor * s.sin(), major + minor * s.cos()),
        }
    }

    pub(crate) fn at(&self, u: f64, s: f64) -> Point3<f64> {
        let (h, rho) = self.parallel(s);
        self.origin + self.axis * h + self.radial(u) * rho
    }

    /// The arc of the parallel at `s` from azimuth `u0` to `u1`, run
    /// toward increasing azimuth, or back from `u1` to `u0`, at `T`.
    pub(crate) fn arc<T: Scalar>(
        &self,
        s: f64,
        (u0, u1): (f64, f64),
        forward: bool,
    ) -> EdgeCurveSpec<T> {
        let (h, rho) = self.parallel(s);
        let (axis, u_ref) = if forward {
            (self.axis, self.e1)
        } else {
            (-self.axis, self.radial(u1))
        };
        let (t0, t1) = if forward { (u0, u1) } else { (0.0, u1 - u0) };
        circle_arc(self.origin + self.axis * h, axis, rho, u_ref, (t0, t1))
    }

    /// The meridian at azimuth `u` from `s0` to `s1`, at `T`: a ruling, or
    /// a sphere's great-circle arc, or a torus's tube circle, run back
    /// where `s1` is the lesser.
    pub(crate) fn meridian<T: Scalar>(&self, u: f64, (s0, s1): (f64, f64)) -> EdgeCurveSpec<T> {
        let (t0, t1) = (s0 + self.shift, s1 + self.shift);
        let r = self.radial(u);
        let way = if t0 < t1 { 1.0 } else { -1.0 };
        let (t0, t1) = (t0 * way, t1 * way);
        match self.kind {
            Kind::Cylinder { .. } | Kind::Cone { .. } => {
                EdgeCurveSpec::line_between(pt(self.at(u, s0)), pt(self.at(u, s1)))
            }
            Kind::Sphere { radius } => circle_arc(
                self.origin,
                (-self.axis).cross(r) * way,
                radius,
                -self.axis,
                (t0, t1),
            ),
            Kind::Torus { major, minor } => circle_arc(
                self.origin + r * major,
                r.cross(self.axis) * way,
                minor,
                r,
                (t0, t1),
            ),
        }
    }
}

/// The arc over `(t0, t1)` of the circle `(center, axis, radius, u_ref)`,
/// at `T`.
fn circle_arc<T: Scalar>(
    center: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
    u_ref: Vec3<f64>,
    (t0, t1): (f64, f64),
) -> EdgeCurveSpec<T> {
    let carrier = Curve3::circle(
        pt(center),
        vc(axis),
        geom_core::Size::fixture(T::from_f64(radius)),
        vc(u_ref),
    );
    EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        T::from_f64(t0),
        T::from_f64(t1),
    )
    .expect("an arc")
}

/// The face of `body` on the surface `kind` picks, and its frame turned
/// to the face: azimuth `u = 0` is the middle of the face's rim, since
/// `revolve` may make a wall of more than one face and a row's windows
/// are placed within `±π/2` of that middle; a cylinder's heights run from
/// the face's lowest vertex; a sphere lune's `u = 0` is a quarter turn to
/// the face's side of its meridian; a torus face's `s = 0` is the middle
/// of its tube span, a quarter turn to the face's side of its rim.
pub(crate) fn wall(body: &Body<f64>, kind: fn(&Surface<f64>) -> bool) -> (FaceKey, Frame) {
    let (face, frame) = body
        .faces()
        .find_map(|(k, _)| {
            let s = body.face_surface(k).ok()?;
            kind(s).then(|| (k, Frame::of(s)))
        })
        .expect("the wall");
    let LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the outer loop is a cycle")
    };
    // The middle of a circle edge of the outer loop, and the face's side
    // of it there (`N × τ`, `N` the outward normal).
    let sense = body.get_face(face).unwrap().sense.signed(1.0);
    let (rim, side) = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .find_map(|h| {
            let half = body.get_half_edge(h)?;
            let edge = body.get_edge(half.edge)?;
            let curve = body.get_curve_geom(edge.curve)?.certified()?;
            let (t0, t1) = curve.params();
            let t = 0.5 * (t0 + t1);
            let tangent = curve.carrier().deriv(t) * if h == edge.he_plus { 1.0 } else { -1.0 };
            let at = curve.carrier().eval(t);
            let normal = match frame.kind {
                Kind::Torus { major, .. } => {
                    let w = at - frame.origin;
                    let radial = w - frame.axis * w.dot(frame.axis);
                    at - (frame.origin + radial / radial.norm() * major)
                }
                _ => at - frame.origin,
            };
            matches!(curve.carrier(), Curve3::Circle(..))
                .then(|| (at, normal.cross(tangent) * sense))
        })
        .expect("a circle edge");
    let w = rim - frame.origin;
    let mut u = w.dot(frame.axis.cross(frame.e1)).atan2(w.dot(frame.e1));
    let mut shift = 0.0;
    match frame.kind {
        // A sphere's circle edge may be a meridian bounding a lune.
        Kind::Sphere { .. } => {
            let along = frame.axis.cross(frame.radial(u));
            if side.dot(along).abs() > 0.5 * side.norm() {
                u += core::f64::consts::FRAC_PI_2 * side.dot(along).signum();
            }
        }
        Kind::Torus { major, .. } => {
            let radial = frame.radial(u);
            let v = w.dot(frame.axis).atan2(w.dot(radial) - major);
            let along = frame.axis * v.cos() - radial * v.sin();
            shift = v + core::f64::consts::FRAC_PI_2 * side.dot(along).signum();
        }
        Kind::Cylinder { .. } | Kind::Cone { .. } => {}
    }
    // A cylinder's heights from its face's lowest vertex along its axis;
    // a cone's slants from its apex.
    let low = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|h| {
            let v = body
                .get_vertex(body.get_half_edge(h).unwrap().start)
                .unwrap();
            (*body.get_point(v.point).unwrap() - frame.origin).dot(frame.axis)
        })
        .fold(f64::INFINITY, f64::min);
    let origin = match frame.kind {
        Kind::Cylinder { .. } => frame.origin + frame.axis * low,
        Kind::Cone { .. } | Kind::Sphere { .. } | Kind::Torus { .. } => frame.origin,
    };
    (
        face,
        Frame {
            origin,
            e1: frame.radial(u),
            shift,
            ..frame
        },
    )
}

pub(crate) fn is_cylinder(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Cylinder { .. })
}

pub(crate) fn is_cone(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Cone(_))
}

pub(crate) fn is_sphere(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Sphere { .. })
}

pub(crate) fn is_torus(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Torus { .. })
}

pub(crate) fn is_sheet(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Spindle { .. })
}

/// **A window planted on `face`**, at `T`: the chart rectangle azimuth
/// `us` × meridian `ss` of the `f64` frame `frame`, its two parallels'
/// arcs and its two meridians, a plug face filling it and its loop a ring
/// of `face`. Grown off `face`'s outer loop wherever the rectangle lies:
/// the Euler doors read no geometry. Returns the plug.
fn plant<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: Frame,
    us: (f64, f64),
    ss: (f64, f64),
) -> FaceKey {
    plant_wound(body, face, frame, us, ss, false)
}

/// **[`plant`], with a pocket for the plug**: from the window's corners
/// square to the axis, down to half the radius of its nearer parallel. Its
/// four walls are planes, through the axis and across it, and its floor is a
/// coaxial cylinder, so no face of it lies on the wall. A bare plug does, and
/// where the wall is not a whole turn with its seam in it, check 12 has the
/// two merged (`topo::merge_faces`).
fn plant_pocket<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: Frame,
    us: (f64, f64),
    ss: (f64, f64),
) {
    let (window, sides) = grow(body, face, frame, us, ss, false);
    let floor = {
        let [(_, a), (_, b)] = [ss.0, ss.1].map(|s| frame.parallel(s));
        0.5 * a.min(b)
    };
    let foot =
        |u: f64, s: f64| frame.origin + frame.axis * frame.parallel(s).0 + frame.radial(u) * floor;
    let corners = [(us.0, ss.0), (us.1, ss.0), (us.1, ss.1), (us.0, ss.1)];
    let tops = corners.map(|(u, s)| pt::<T>(frame.at(u, s)));
    let feet = corners.map(|(u, s)| pt::<T>(foot(u, s)));
    let down: Vec<_> = (0..4)
        .map(|i| {
            let site = MevSite::Fan {
                he1: sides[i],
                he2: sides[i],
            };
            let line = EdgeCurveSpec::line_between(tops[i], feet[i]);
            body.mev(site, feet[i], line, tol()).unwrap()
        })
        .collect();
    let ring = |s: f64, forward: bool| {
        let centre = frame.origin + frame.axis * frame.parallel(s).0;
        let (axis, from) = if forward {
            (frame.axis, us.0)
        } else {
            (-frame.axis, us.1)
        };
        circle_arc::<T>(centre, axis, floor, frame.radial(from), (0.0, us.1 - us.0))
    };
    let line = |i: usize, j: usize| EdgeCurveSpec::line_between(feet[i], feet[j]);
    let round = |u: f64| frame.axis.cross(frame.radial(u));
    let walls = [
        (ring(ss.0, true), frame.axis),
        (line(1, 2), -round(us.1)),
        (ring(ss.1, false), -frame.axis),
        (line(3, 0), round(us.0)),
    ];
    let placed = |at: Point3<f64>, w: Vec3<f64>, u: Vec3<f64>| {
        geom::Frame::new(at, w, u).fixture_at(T::from_f64)
    };
    let sense = geom_brep::FaceSense::ALONG;
    let mut halves: Vec<_> = down.iter().map(|d| d.he_plus).collect();
    halves.extend(sides);
    // Its half on the floor, once made: the last wall closes on it.
    let mut first_side = None;
    for (i, (curve, normal)) in walls.into_iter().enumerate() {
        let across = frame.radial(if i == 1 { us.1 } else { us.0 });
        let at = foot(corners[i].0, corners[i].1);
        let surface = Surface::Plane {
            frame: placed(at, normal, across),
        };
        let chords = MefSite::Chords {
            he1: down[i].he_minus,
            he2: if i == 3 {
                first_side.unwrap()
            } else {
                down[i + 1].he_minus
            },
        };
        let made = body
            .mef(chords, curve, FaceSurface::New { surface, sense }, tol())
            .unwrap();
        halves.push(made.he_plus);
        first_side.get_or_insert(made.he_plus);
    }
    let surface = Surface::Cylinder {
        frame: placed(frame.origin, frame.axis, frame.radial(us.0)),
        radius: geom::Radius::fixture(T::from_f64(floor), tol()),
    };
    body.set_face_surface(window, FaceSurface::New { surface, sense })
        .unwrap();
    describe(body, halves);
}

/// [`plant`], the window's corners walked the other way round when
/// `as_outer`: the ring left on `face` is then wound as an outer loop, so
/// it bounds the window's rectangle on the face's side rather than off it.
fn plant_wound<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: Frame,
    us: (f64, f64),
    ss: (f64, f64),
    as_outer: bool,
) -> FaceKey {
    let (plug, sides) = grow(body, face, frame, us, ss, as_outer);
    describe(body, sides);
    plug
}

/// Describes the edges of `halves` on the faces they now part, and mints the
/// body's rows.
fn describe<T: Scalar>(body: &mut Body<T>, halves: impl IntoIterator<Item = HalfEdgeKey>) {
    for h in halves {
        let edge = body.get_half_edge(h).unwrap().edge;
        body.describe_at_rest(edge, tol()).unwrap();
    }
    topo::mint_pcurves(body, tol()).unwrap();
}

/// [`plant_wound`] with the window's edges not yet described: the plug, and
/// its half-edges from corner 0 round to it again.
fn grow<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: Frame,
    us: (f64, f64),
    ss: (f64, f64),
    as_outer: bool,
) -> (FaceKey, [HalfEdgeKey; 4]) {
    let f = body.get_face(face).unwrap();
    let LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary else {
        panic!("the outer loop is a cycle")
    };
    let corners = if as_outer {
        [(us.1, ss.0), (us.0, ss.0), (us.0, ss.1), (us.1, ss.1)]
    } else {
        [(us.0, ss.0), (us.1, ss.0), (us.1, ss.1), (us.0, ss.1)]
    };
    let p = corners.map(|(u, s)| pt::<T>(frame.at(u, s)));
    // The four sides: from corner 0 to 1, 1 to 2 and 2 to 3 in walk order,
    // and the closing chord's curve from corner 0 to 3 (each curve starts
    // where its edge does).
    let sides = if as_outer {
        [
            frame.arc(ss.0, us, false),
            frame.meridian(us.0, ss),
            frame.arc(ss.1, us, true),
            frame.meridian(us.1, ss),
        ]
    } else {
        [
            frame.arc(ss.0, us, true),
            frame.meridian(us.1, ss),
            frame.arc(ss.1, us, false),
            frame.meridian(us.0, ss),
        ]
    };
    let [s01, s12, s23, s30] = sides;
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            p[0],
            tol(),
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let a = body.mev(fan(strut.he_minus), p[1], s01, tol()).unwrap();
    let b = body.mev(fan(a.he_minus), p[2], s12, tol()).unwrap();
    let c = body.mev(fan(b.he_minus), p[3], s23, tol()).unwrap();
    let close = body
        .mef(
            MefSite::Chords {
                he1: a.he_plus,
                he2: c.he_minus,
            },
            s30,
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    assert!(
        !body.get_face(face).unwrap().rings.is_empty(),
        "the window is a ring of the wall"
    );
    let round = [a.he_plus, b.he_plus, c.he_plus, close.he_minus];
    (close.face, round)
}

/// `face` of the `f64` body `at_f64`, in `body`: the face in the same arena
/// place, since both were built by the same doors in the same order.
pub(crate) fn same_face<T: Scalar>(at_f64: &Body<f64>, face: FaceKey, body: &Body<T>) -> FaceKey {
    let k = at_f64.faces().position(|(f, _)| f == face).unwrap();
    body.faces().nth(k).unwrap().0
}

/// The region arm's findings in `body`'s tier-3 report.
fn region_findings<T: Scalar>(body: &Body<T>) -> Vec<ValidationError> {
    match topo::validate_geometric_structural(body, tol()) {
        Ok(()) => Vec::new(),
        Err(errors) => errors
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    ValidationError::CycleOffFaceSide { .. }
                        | ValidationError::CycleSideUndecided { .. }
                        | ValidationError::EssentialCyclesUnpaired { .. }
                )
            })
            .collect(),
    }
}

/// The honest body passes every tier-3 check; the misplaced one is
/// refused by the region arm on `face`, and by nothing else.
fn honest_then_misplaced<T: Scalar>(
    name: &str,
    honest: &Body<T>,
    misplaced: &Body<T>,
    face: FaceKey,
) {
    assert_eq!(
        topo::validate_geometric_structural(honest, tol()),
        Ok(()),
        "[{name}] the window in the face validates"
    );
    let errors = topo::validate_geometric_structural(misplaced, tol()).unwrap_err();
    assert!(
        errors.iter().all(|e| matches!(
            e,
            ValidationError::CycleOffFaceSide { face: f, .. } if *f == face
        )),
        "[{name}] only the region arm refuses, on the wall: {errors:?}"
    );
    assert!(
        !errors.is_empty(),
        "[{name}] the misplaced window is refused"
    );
}

/// **P09, a cone band less a window outside it** (CONEARM's probe, the
/// cone of half-angle ½ at the apex): the band over slant `[1, 2]` with a
/// window over slant `[3, 3.3]` and an azimuth span of 1 (the probe's
/// `[1, 2]`, centred on the wall, [`wall`]). The honest twin's
/// window is over slant `[1.3, 1.7]`.
#[test]
fn a_cone_band_refuses_a_window_beyond_its_rim() {
    let (c, s) = (0.5_f64.cos(), 0.5_f64.sin());
    let band = revolved_polygon(&[(s, c), (2.0 * s, 2.0 * c), (0.0, 2.0 * c), (0.0, c)]);
    let (face, frame) = wall(&band, is_cone);
    let mut honest = band.clone();
    plant(&mut honest, face, frame, (-0.5, 0.5), (1.3, 1.7));
    let mut misplaced = band;
    plant(&mut misplaced, face, frame, (-0.5, 0.5), (3.0, 3.3));
    honest_then_misplaced("P09", &honest, &misplaced, face);
}

/// **A lemon band reads its window's side at tier 3**: a barrel, the
/// lemon meridian `R = −1/2`, `r = 1` cut at heights `±0.4` and capped by
/// two discs, revolved a whole turn, a window planted on one of its two
/// half-turn sheet faces. The sheet's point door reads the window's ring
/// against the face's outer loop: the honest window over tube angles
/// `±0.2` raises no region finding, and the misplaced one over
/// `[0.6, 0.8]`, past the rim at `0.41` and short of the apex at `1.05`,
/// is refused on the sheet face. No volume lane reads a ring on a
/// spindle's sheet, so the honest one's only finding is
/// `RingOnCurvedFace` on it. Red if tier 3 reads a sheet face's cycles
/// wrongly, or leaves them unread, or if the volume walk hands a ringed
/// sheet to a lane that reads one loop.
#[test]
fn a_lemon_band_refuses_a_window_beyond_its_rim() {
    let h = 0.4_f64;
    let x = -0.5 + (1.0 - h * h).sqrt();
    let bulge = (2.0 * h.asin() / 4.0).tan();
    let barrel = revolved(&[(0.0, -h, 0.0), (x, -h, bulge), (x, h, 0.0), (0.0, h, 0.0)]);
    let (face, frame) = wall(&barrel, is_sheet);
    // `wall` turns the frame to the middle of a circle edge, here one of
    // the face's meridians: the face is the half turn to one side of it.
    let Surface::Spindle { frame: stored, .. } = *barrel.face_surface(face).unwrap() else {
        panic!("a sheet face")
    };
    let seam = frame
        .e1
        .dot(stored.axis().cross(stored.u_ref()))
        .atan2(frame.e1.dot(stored.u_ref()));
    let half = core::f64::consts::FRAC_PI_2;
    let band = geom_core::Band::linear(tol()).unwrap();
    let side = match topo::cell_region::station_region(&barrel, face, (seam + half, 0.0), band) {
        Some(topo::FaceContainment::In) => half,
        _ => -half,
    };
    let (us, at) = ((side - 0.4, side + 0.4), |v0: f64, v1: f64| {
        (v0 - frame.shift, v1 - frame.shift)
    });
    let mut honest = barrel.clone();
    plant_pocket(&mut honest, face, frame, us, at(-0.2, 0.2));
    let mut misplaced = barrel;
    plant_pocket(&mut misplaced, face, frame, us, at(0.6, 0.8));
    assert_eq!(
        region_findings(&honest),
        [],
        "the window in the face validates"
    );
    let honest = topo::validate_geometric(&honest, tol()).expect_err("no volume lane");
    assert!(
        matches!(
            honest.as_slice(),
            [ValidationError::VolumeUncomputable {
                source: topo::MassPropsError::RingOnCurvedFace { face: f },
                ..
            }] if *f == face
        ),
        "the ringed sheet's volume is refused by name: {honest:?}"
    );
    let errors = region_findings(&misplaced);
    assert!(
        !errors.is_empty()
            && errors.iter().all(
                |e| matches!(e, ValidationError::CycleOffFaceSide { face: f, .. } if *f == face)
            ),
        "the misplaced window is refused on the sheet face: {errors:?}"
    );
}

/// **P47, a cone cap with a window outside it**: the cap from the apex
/// to the rim at slant 2, with a window over slant `[3, 3.5]` and an
/// azimuth span of 1. The honest twin's is over slant `[1, 1.5]`.
#[test]
fn a_cone_cap_refuses_a_window_beyond_its_rim() {
    let (c, s) = (0.5_f64.cos(), 0.5_f64.sin());
    let cap = revolved_polygon(&[(0.0, 0.0), (2.0 * s, 2.0 * c), (0.0, 2.0 * c)]);
    let (face, frame) = wall(&cap, is_cone);
    let mut honest = cap.clone();
    plant(&mut honest, face, frame, (-0.5, 0.5), (1.0, 1.5));
    let mut misplaced = cap;
    plant(&mut misplaced, face, frame, (-0.5, 0.5), (3.0, 3.5));
    honest_then_misplaced("P47", &honest, &misplaced, face);
}

/// **P49, a window face holding a hole outside it**: on the band over
/// slant `[0.5, 2.5]`, the plug of the window slant `[1, 2]` × azimuth
/// `[-0.5, 0.5]` (centred on the wall) holds a hole over slant
/// `[1.2, 1.4]` and azimuth `[1, 1.5]`, beside it as the probe's `[3, 3.5]`
/// is beside `[1, 2]`. The honest twin's hole is over azimuth `[-0.3, 0]`.
#[test]
fn a_cone_window_refuses_a_hole_beside_it() {
    let (c, s) = (0.5_f64.cos(), 0.5_f64.sin());
    let mut band = revolved_polygon(&[
        (0.5 * s, 0.5 * c),
        (2.5 * s, 2.5 * c),
        (0.0, 2.5 * c),
        (0.0, 0.5 * c),
    ]);
    let (wall_face, frame) = wall(&band, is_cone);
    let window = plant(&mut band, wall_face, frame, (-0.5, 0.5), (1.0, 2.0));
    let mut honest = band.clone();
    plant(&mut honest, window, frame, (-0.3, 0.0), (1.2, 1.4));
    let mut misplaced = band;
    plant(&mut misplaced, window, frame, (1.0, 1.5), (1.2, 1.4));
    honest_then_misplaced("P49", &honest, &misplaced, window);
}

/// **A ring inside another ring on a cylinder**: two windows on a
/// cylinder's wall, the second inside the first. Each alone validates.
#[test]
fn a_cylinder_wall_refuses_a_ring_inside_another() {
    let tube = revolved_polygon(&[(1.0, 0.0), (1.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let (face, frame) = wall(&tube, is_cylinder);
    let mut honest = tube.clone();
    plant(&mut honest, face, frame, (-0.9, -0.1), (0.5, 1.5));
    plant(&mut honest, face, frame, (0.1, 0.9), (0.5, 1.5));
    let mut misplaced = tube;
    plant(&mut misplaced, face, frame, (-0.9, -0.1), (0.5, 1.5));
    plant(&mut misplaced, face, frame, (-0.7, -0.3), (0.8, 1.2));
    honest_then_misplaced("cylinder rings", &honest, &misplaced, face);
    assert_eq!(
        region_findings(&misplaced).len(),
        1,
        "one ring lies in the other, and the other outside the first"
    );
}

/// **A ring inside another ring on a sphere**: two windows on a ball's
/// face, the second inside the first. Two windows apart validate.
#[test]
fn a_sphere_face_refuses_a_ring_inside_another() {
    let ball = revolved_disc::<f64>();
    let (face, frame) = wall(&ball, is_sphere);
    let mut honest = ball.clone();
    plant_pocket(&mut honest, face, frame, (-0.9, -0.1), (1.0, 2.0));
    plant_pocket(&mut honest, face, frame, (0.1, 0.9), (1.0, 2.0));
    let mut misplaced = ball;
    plant_pocket(&mut misplaced, face, frame, (-0.9, -0.1), (1.0, 2.0));
    plant_pocket(&mut misplaced, face, frame, (-0.7, -0.3), (1.3, 1.7));
    honest_then_misplaced("sphere rings", &honest, &misplaced, face);
}

/// **A torus face's essential pair**: each of the donut's two faces is
/// the band between two parallels, which wind the azimuth once each,
/// opposite ways (the lift's integers, `surface_cycle_windings`), and the donut
/// validates. The same face with one parallel's stored joint element
/// moved two periods reads two cycles wound the same way, which bound no
/// band, and the region arm names it; nothing in the face's geometry
/// changed, so the row pins that the arm reads the lift's integers.
#[test]
fn a_torus_face_reads_its_essential_cycles_as_one_pair() {
    let honest = donut::<f64>();
    assert_eq!(
        topo::validate_geometric_structural(&honest, tol()),
        Ok(()),
        "the donut validates"
    );
    let (face, cycles) = honest
        .faces()
        .find_map(|(face, _)| {
            matches!(honest.face_surface(face), Ok(Surface::Torus { .. })).then(|| {
                let cycles = topo::surface_boundary::surface_cycle_windings(&honest, face).unwrap();
                (face, cycles)
            })
        })
        .expect("a torus face");
    let windings: Vec<i32> = cycles
        .iter()
        .map(|(_, w)| w.expect("every joint is minted").deck.u)
        .collect();
    assert_eq!(windings.len(), 2, "two parallels bound the face");
    assert_eq!(windings[0], -windings[1], "wound opposite: {windings:?}");
    assert_ne!(windings[0], 0, "each winds the azimuth: {windings:?}");
    let mut misread = honest.clone();
    let h = cycles[0].0[0];
    let element = misread.joint(h).expect("a minted joint");
    let turned = topo::Deck {
        u: element.deck().u - 2 * windings[0],
        ..element.deck()
    };
    misread.attach_joint(h, topo::JointElement(turned));
    let errors = topo::validate_geometric_structural(&misread, tol()).unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::EssentialCyclesUnpaired { face: f, essential: 2 } if *f == face
        )),
        "the region arm names the face: {errors:?}"
    );
}

/// **A cycle read in band escalates typed** (D4 ¶1): on a cylinder wall,
/// a second window whose every corner stands `3ε` off the first one's
/// corners along both chart directions, so each corner's distance to the
/// first window's boundary is in the sliver band (between ε and K·ε).
/// Whether the two rings meet is refused undecided
/// (`RingPairContactEscalated`) with the margin, never passed, and no vertex
/// of either is then placed against the other.
#[test]
fn a_cycle_read_in_band_escalates_with_its_margin() {
    let tube = revolved_polygon(&[(1.0, 0.0), (1.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let (face, frame) = wall(&tube, is_cylinder);
    let d = 3.0 * tol().eps();
    let mut body = tube;
    plant(&mut body, face, frame, (-0.6, 0.6), (0.5, 1.5));
    plant(
        &mut body,
        face,
        frame,
        (-0.6 - d, 0.6 + d),
        (0.5 - d, 1.5 + d),
    );
    let errors = topo::validate_geometric_structural(&body, tol()).unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::RingPairContactEscalated { face: f, source, .. }
                if *f == face && !source.margin.is_invalid()
        )),
        "the pair escalates on the wall: {errors:?}"
    );
    assert!(
        !errors
            .iter()
            .any(|e| matches!(e, ValidationError::CycleOffFaceSide { .. })),
        "no side is read off a margin in band: {errors:?}"
    );
}

/// **A sliver beside a pole passes** (PR 6054's near-pole false refusal,
/// read now through the doors): a window face 10 µm tall, 1 cm from the
/// ball's south pole, holds neither pole and lies in its lune, and the
/// body validates. The pole's side of the sliver is the sphere door's
/// reading at the pole, which no chart polygon approximates.
#[test]
fn a_sliver_beside_a_pole_passes() {
    let (height, eps) = (1e-5, tol().eps());
    if height <= 2.0 * tol().k() * eps {
        println!(
            "SKIPPED at ε {eps:e}: a {height:e} edge is within twice the band, and the window \
             does not build"
        );
        return;
    }
    let mut ball = revolved_disc::<f64>();
    let (face, frame) = wall(&ball, is_sphere);
    plant_pocket(&mut ball, face, frame, (-0.5, 0.5), (0.01, 0.01 + height));
    assert_eq!(
        topo::validate_geometric_structural(&ball, tol()),
        Ok(()),
        "the sliver beside the pole validates"
    );
}

/// A window's chart rectangle: its azimuth span and its meridian span.
type Window = ((f64, f64), (f64, f64));

/// **Contractible rings on a torus face, at `T`**: on the donut's face
/// (its band between two parallels), a window in the face validates; the
/// same window moved half a tube turn, off the face, is refused, as is a
/// window nested inside another; two windows side by side validate. Each
/// contractible cycle is read against the other alone and against the
/// essential pair, and the essential pair against each window alone
/// (`topo::one_region`).
fn torus_rings<T: Scalar>(scalar: &str) {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let donut = donut::<T>();
    let face = same_face(&at_f64, face64, &donut);
    let honest = |windows: &[Window]| {
        let mut body = donut.clone();
        for &(us, ss) in windows {
            plant(&mut body, face, frame, us, ss);
        }
        body
    };
    let one = honest(&[((-0.3, 0.3), (-0.4, 0.4))]);
    let off = honest(&[(
        (-0.3, 0.3),
        (core::f64::consts::PI - 0.4, core::f64::consts::PI + 0.4),
    )]);
    honest_then_misplaced(
        &format!("{scalar}: torus ring off the face"),
        &one,
        &off,
        face,
    );
    // The review's probe (PR 6163, `review_probe::windows_at_interval`):
    // azimuth `[-0.5, -0.1]` and `[0.1, 0.5]` over tube angle `[1, 2]`,
    // which this face spans.
    let probe = (1.0 - frame.shift, 2.0 - frame.shift);
    assert!(
        probe.0 > -core::f64::consts::FRAC_PI_2 && probe.1 < core::f64::consts::FRAC_PI_2,
        "[{scalar}] the probe's windows lie on the face: {probe:?}"
    );
    let windows = honest(&[((-0.5, -0.1), probe), ((0.1, 0.5), probe)]);
    assert_eq!(
        topo::validate_geometric_structural(&windows, tol()),
        Ok(()),
        "[{scalar}] the review's two windows apart validate"
    );
    let apart = honest(&[((-0.5, -0.1), (-0.5, 0.5)), ((0.1, 0.5), (-0.5, 0.5))]);
    let nested = honest(&[((-0.5, 0.5), (-0.5, 0.5)), ((-0.2, 0.2), (-0.2, 0.2))]);
    honest_then_misplaced(
        &format!("{scalar}: torus ring in a ring"),
        &apart,
        &nested,
        face,
    );
    assert_eq!(
        region_findings(&nested).len(),
        1,
        "[{scalar}] one ring lies in the other, and the other outside the first"
    );
}

#[test]
fn a_torus_face_refuses_a_ring_off_it_or_inside_another() {
    torus_rings::<f64>("f64");
}

/// **The same at the certified scalar.** Two windows apart on the torus
/// face were refused here once (`CycleSideUndecided`,
/// `topo::TorusRegionRead::Component` over `[-1.38, 2.37]`): a meridian leg
/// from one window's corner has a root at its own start on the plane of
/// the other's parallel, and the torus door unwound it onto the branch of
/// a whole turn about `π`, whose cut that root straddles
/// ([`windows_on_an_azimuth_grid`] states the cause and the fix).
#[test]
fn a_torus_face_refuses_a_ring_off_it_or_inside_another_at_the_certified_scalar() {
    torus_rings::<geom_core::Interval>("interval");
}

/// **A ring inside another ring on a sphere, at the certified scalar**:
/// the f64 row's pair, read at `Interval`.
#[test]
fn a_sphere_face_refuses_a_ring_inside_another_at_the_certified_scalar() {
    let at_f64 = revolved_disc::<f64>();
    let (face64, frame) = wall(&at_f64, is_sphere);
    let ball = revolved_disc::<geom_core::Interval>();
    let face = same_face(&at_f64, face64, &ball);
    let mut honest = ball.clone();
    plant_pocket(&mut honest, face, frame, (-0.9, -0.1), (1.0, 2.0));
    plant_pocket(&mut honest, face, frame, (0.1, 0.9), (1.0, 2.0));
    let mut misplaced = ball;
    plant_pocket(&mut misplaced, face, frame, (-0.9, -0.1), (1.0, 2.0));
    plant_pocket(&mut misplaced, face, frame, (-0.7, -0.3), (1.3, 1.7));
    honest_then_misplaced("interval: sphere rings", &honest, &misplaced, face);
}

/// **A sense-flipped face is check 6's, reported once**: the cylinder
/// wall holding two windows apart, its sense bit flipped, puts each of its
/// cycles off its own side of the others. Check 6 refuses the flip
/// (`CurvedSenseInverted`), and the region arm skips the face it refused
/// rather than naming every cycle again.
#[test]
fn a_sense_flipped_wall_is_refused_by_check_6_alone() {
    let tube = revolved_polygon(&[(1.0, 0.0), (1.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let (face, frame) = wall(&tube, is_cylinder);
    let mut body = tube;
    plant(&mut body, face, frame, (-0.9, -0.1), (0.5, 1.5));
    plant(&mut body, face, frame, (0.1, 0.9), (0.5, 1.5));
    assert_eq!(
        topo::validate_geometric_structural(&body, tol()),
        Ok(()),
        "the honest wall validates"
    );
    let flipped = body
        .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
        .unwrap();
    let errors = topo::validate_geometric_structural(&flipped, tol()).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face: f } if *f == face)),
        "check 6 refuses the flip: {errors:?}"
    );
    assert_eq!(
        region_findings(&flipped),
        Vec::new(),
        "the region arm does not read the face check 6 refused"
    );
}

/// **A torus cycle with no stored joint element has no winding**: the
/// donut's face with one parallel's element taken away reads that cycle's
/// winding as `None`, and the region arm exempts the face (check 8
/// reports the missing element), never reading the gap as the identity.
/// Read as the identity, the parallel would be contractible, and the face
/// would hold one essential cycle, refused `EssentialCyclesUnpaired`.
#[test]
fn a_torus_cycle_missing_a_joint_element_is_not_read_as_contractible() {
    let mut donut = donut::<f64>();
    let (face, _) = wall(&donut, is_torus);
    let cycles = topo::surface_boundary::surface_cycle_windings(&donut, face).unwrap();
    let h = cycles[0].0[0];
    donut.detach_joint(h).expect("a minted joint");
    let cycles = topo::surface_boundary::surface_cycle_windings(&donut, face).unwrap();
    assert_eq!(
        cycles[0].1, None,
        "the cycle missing an element has no winding"
    );
    assert!(
        cycles[1].1.is_some(),
        "the other parallel keeps its winding"
    );
    assert_eq!(
        region_findings(&donut),
        Vec::new(),
        "the region arm exempts the face, refusing nothing"
    );
}

/// **Windows on an azimuth grid, at `T`**: two windows over one azimuth
/// span and disjoint tube spans, `(-1, -0.1)` and `(0.1, 1)` about the
/// donut face's middle, validate; so does every point of the face on a
/// window's meridian line off the window, which the uncut door places in
/// the face. A parallel leg from a point on a meridian edge's plane meets
/// that edge at its own start, and the leg is a whole turn, endless, so
/// its start is no end of it (`region::meetings`): at `Interval` the
/// meeting is no cut's hull.
fn windows_on_an_azimuth_grid<T: Scalar>(scalar: &str) {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let donut = donut::<T>();
    let face = same_face(&at_f64, face64, &donut);
    let mut stacked = donut.clone();
    plant(&mut stacked, face, frame, (-0.5, 0.5), (-1.0, -0.1));
    plant(&mut stacked, face, frame, (-0.5, 0.5), (0.1, 1.0));
    assert_eq!(
        topo::validate_geometric_structural(&stacked, tol()),
        Ok(()),
        "[{scalar}] two windows stacked in tube angle validate"
    );
    let mut one = donut;
    plant(&mut one, face, frame, (-0.3, 0.3), (-0.4, 0.4));
    let band = geom_core::Band::linear(tol()).unwrap();
    for (u, s) in [(-0.3, -1.0), (-0.3, -0.45), (-0.3, 0.6), (0.3, -1.0)] {
        assert_eq!(
            topo::curved_face_containment(&one, face, pt(frame.at(u, s)), band),
            Ok(Some(topo::FaceContainment::In)),
            "[{scalar}] the point ({u}, {s}) on the window's meridian line, off it"
        );
    }
}

#[test]
fn windows_on_an_azimuth_grid_validate() {
    windows_on_an_azimuth_grid::<f64>("f64");
}

#[test]
fn windows_on_an_azimuth_grid_validate_at_the_certified_scalar() {
    windows_on_an_azimuth_grid::<geom_core::Interval>("interval");
}

/// **Windows a hair apart in tube angle, at `T`**: two windows over one
/// azimuth span, mirrored about the donut face's middle, `(-1, -g)` and
/// `(g, 1)`, validate for gaps `2g` from 2 mrad up, far clear of the band
/// at every ε. Their near parallels share one plane, which runs within
/// `r·g²/2` of the top of every meridian leg's circle, so their crossings
/// with a meridian leg are not read as that plane's roots: a near-double
/// root, whose margin falls inside the band at a coarse ε or whose root
/// slack does at a fine one, would leave the windows unread. The face's
/// seam vertices also stand at the azimuth opposite the windows' middle,
/// where an edge's angle lies at the cut of its span's branch.
fn windows_a_hair_apart<T: Scalar>(scalar: &str) {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let donut = donut::<T>();
    let face = same_face(&at_f64, face64, &donut);
    for g in [0.001, 0.003, 0.01] {
        let mut body = donut.clone();
        plant(&mut body, face, frame, (-0.5, 0.5), (-1.0, -g));
        plant(&mut body, face, frame, (-0.5, 0.5), (g, 1.0));
        assert_eq!(
            topo::validate_geometric_structural(&body, tol()),
            Ok(()),
            "[{scalar}] two windows {} rad apart in tube angle validate (ε {})",
            2.0 * g,
            tol().eps()
        );
    }
}

#[test]
fn torus_windows_a_hair_apart_in_tube_angle_validate() {
    windows_a_hair_apart::<f64>("f64");
}

#[test]
fn torus_windows_a_hair_apart_in_tube_angle_validate_at_the_certified_scalar() {
    windows_a_hair_apart::<geom_core::Interval>("interval");
}

/// **A torus window read in band escalates typed, at `T`**: on the donut's
/// face, a second window whose every corner stands `3ε` off the first
/// one's corners along both chart directions (the tube's radius is 1, so
/// a tube angle is an arc length), so whether the two rings meet is refused
/// undecided (`RingPairContactEscalated`) with its margin, never passed, and
/// no vertex of either is then placed against the other. It does not reach the torus door's cosine
/// reading at an arc's span end, which the topo unit row
/// `a_point_opposite_an_arcs_middle_is_past_its_span` and
/// `points_of_the_other_half_read_off_a_face_holding_a_window_at_the_certified_scalar`
/// pin.
fn a_torus_window_read_in_band<T: Scalar>(scalar: &str) {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let mut body = donut::<T>();
    let face = same_face(&at_f64, face64, &body);
    let d = 3.0 * tol().eps();
    plant(&mut body, face, frame, (-0.3, 0.3), (-0.4, 0.4));
    plant(
        &mut body,
        face,
        frame,
        (-0.3 - d, 0.3 + d),
        (-0.4 - d, 0.4 + d),
    );
    let errors = topo::validate_geometric_structural(&body, tol()).unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::RingPairContactEscalated { face: f, source, .. }
                if *f == face && !source.margin.is_invalid()
        )),
        "[{scalar}] the pair escalates on the face: {errors:?}"
    );
    assert!(
        !errors
            .iter()
            .any(|e| matches!(e, ValidationError::CycleOffFaceSide { .. })),
        "[{scalar}] and reads no side: {errors:?}"
    );
}

#[test]
fn a_torus_window_read_in_band_escalates_with_its_margin() {
    a_torus_window_read_in_band::<f64>("f64");
}

#[test]
fn a_torus_window_read_in_band_escalates_with_its_margin_at_the_certified_scalar() {
    a_torus_window_read_in_band::<geom_core::Interval>("interval");
}

/// **A ring wound as an outer loop, refused by the essential pair's
/// readings alone** (M5a, PR 6163's re-check): on the donut's face, a
/// window whose ring on the face is walked the other way round, so the
/// region it bounds is the window's own rectangle. The ring's vertices lie
/// on the face's side of the essential pair (between its two parallels),
/// so the ring read against the pair passes; each parallel read against
/// the ring alone lies outside the rectangle, off the face's side, and is
/// refused. Drop those two readings and the wall draws no finding. The
/// plug, its outer loop now wound as a ring, is by its bit all of the torus
/// outside it, which is check 6's (`TorusFaceOutsideItsLoops`), a different
/// face.
fn a_ring_wound_as_an_outer_loop<T: Scalar>(scalar: &str) {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let donut = donut::<T>();
    let face = same_face(&at_f64, face64, &donut);
    let pair: Vec<topo::VertexKey> = topo::surface_boundary::surface_cycle_windings(&donut, face)
        .unwrap()
        .iter()
        .flat_map(|(cycle, _)| cycle.iter().map(|&h| donut.get_half_edge(h).unwrap().start))
        .collect();
    let mut honest = donut.clone();
    plant(&mut honest, face, frame, (-0.3, 0.3), (-0.4, 0.4));
    assert_eq!(
        topo::validate_geometric_structural(&honest, tol()),
        Ok(()),
        "[{scalar}] the window in the face validates"
    );
    let mut wound = donut;
    let plug = plant_wound(&mut wound, face, frame, (-0.3, 0.3), (-0.4, 0.4), true);
    let errors = topo::validate_geometric_structural(&wound, tol()).unwrap_err();
    let (on_wall, elsewhere): (Vec<_>, Vec<_>) = errors.iter().partition(
        |e| matches!(e, ValidationError::CycleOffFaceSide { face: f, .. } if *f == face),
    );
    assert!(
        !on_wall.is_empty()
            && on_wall.iter().all(|e| matches!(
                e,
                ValidationError::CycleOffFaceSide { at, .. } if pair.contains(at)
            )),
        "[{scalar}] the wall is refused at the pair's vertices, read against the ring: {errors:?}"
    );
    // The plug's bit is turned, and with it the torus is claimed twice.
    assert!(
        elsewhere.iter().all(|e| matches!(
            e,
            ValidationError::TorusFaceOutsideItsLoops { face: f }
            | ValidationError::SeamRegionOvercovered { face: f, times: 2 } if *f == plug
        )),
        "[{scalar}] nothing else refuses but check 6 on the plug: {errors:?}"
    );
}

#[test]
fn a_torus_ring_wound_as_an_outer_loop_is_refused_by_the_pair() {
    a_ring_wound_as_an_outer_loop::<f64>("f64");
}

#[test]
fn a_torus_ring_wound_as_an_outer_loop_is_refused_by_the_pair_at_the_certified_scalar() {
    a_ring_wound_as_an_outer_loop::<geom_core::Interval>("interval");
}

/// **A point beside one window reads in the face at the certified
/// scalar** (PR 6163's re-check, `recheck_e1_gap_door`): one window over
/// tube angle `(-1, -0.1)` on the donut's face, and points on the face's
/// middle circle (`s = 0`) at azimuths beside and across from it. A
/// meridian leg's root on the window's parallel edge is a whole turn wide
/// at `Interval`, so its point's `ρ` cannot tell the plane's two parallels
/// apart; its azimuth, read off the point's own coordinates, lies past the
/// edge's span, which is no crossing whichever parallel it lies on.
#[test]
fn a_point_beside_one_torus_window_reads_in_the_face_at_the_certified_scalar() {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let donut = donut::<geom_core::Interval>();
    let face = same_face(&at_f64, face64, &donut);
    let band = geom_core::Band::linear(tol()).unwrap();
    for windows in [
        vec![((-0.5, 0.5), (-1.0, -0.1))],
        vec![((-0.5, 0.5), (-1.0, -0.1)), ((-0.5, 0.5), (0.1, 1.0))],
    ] {
        let mut body = donut.clone();
        for &(us, ss) in &windows {
            plant(&mut body, face, frame, us, ss);
        }
        for u in [0.0, 0.2, 1.0, -0.6] {
            assert_eq!(
                topo::curved_face_containment(&body, face, pt(frame.at(u, 0.0)), band),
                Ok(Some(topo::FaceContainment::In)),
                "the point ({u}, 0) beside {windows:?}"
            );
        }
    }
}

/// **Two windows at opposite azimuths on the donut's face validate at
/// `f64` and at the certified scalar**: `((-1.2, -0.2), (-0.4, 0.4))` and
/// the same window turned a half turn about the axis. A parallel leg from
/// a corner of one window meets the other window's meridian edges exactly
/// opposite its start, where a place read by `atan2` sat on its branch
/// cut and enclosed `[0, π·ρ]` at `Interval`, refusing the face
/// `CycleSideUndecided`; the swept angle read by the half-angle form has
/// no cut.
fn antipodal_windows<T: Scalar>(scalar: &str) {
    let pi = core::f64::consts::PI;
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let mut body = donut::<T>();
    let face = same_face(&at_f64, face64, &body);
    plant(&mut body, face, frame, (-1.2, -0.2), (-0.4, 0.4));
    plant(&mut body, face, frame, (pi - 1.2, pi - 0.2), (-0.4, 0.4));
    assert_eq!(
        region_findings(&body),
        Vec::new(),
        "two windows at opposite azimuths, at {scalar}"
    );
}

#[test]
fn two_windows_at_opposite_azimuths_validate() {
    antipodal_windows::<f64>("f64");
    antipodal_windows::<geom_core::Interval>("Interval");
}

/// **Points of the donut's other half read off the face holding a
/// window, at the certified scalar**: one window centred on the upper
/// face's middle, and points of the lower face at the seam's azimuth,
/// opposite the window, read against the upper face. Each is out of it.
/// A crossing whose span reading and cosine reading are both in band
/// keeps the refusal: read as past the span, these points read in.
#[test]
fn points_of_the_other_half_read_off_a_face_holding_a_window_at_the_certified_scalar() {
    let at_f64 = donut::<f64>();
    let (face64, frame) = wall(&at_f64, is_torus);
    let mut body = donut::<geom_core::Interval>();
    let face = same_face(&at_f64, face64, &body);
    plant(&mut body, face, frame, (-0.5, 0.5), (-0.4, 0.4));
    let band = geom_core::Band::linear(tol()).unwrap();
    for q in [
        Point3::new(1.000025204894118, -0.007099940348317025, 0.0),
        Point3::new(1.4770746457600645, -0.8523784804258246, 0.0),
        Point3::new(2.0, -1.0, 0.0),
        Point3::new(2.9955625368671877, -0.09410225920013583, 0.0),
    ] {
        assert_eq!(
            topo::curved_face_containment(&body, face, pt(q), band),
            Ok(Some(topo::FaceContainment::Out)),
            "the point {q:?} of the lower face, read against the upper"
        );
    }
}

/// **A point clear of a lune's pole vertex by more than the band reads
/// on its own side of the face**: on the 90° lune of a revolved ball
/// (poles on `y`) and its 270° complement, at the band `(1e-12, 1e-11)`,
/// points `2e-11` off the north pole decide out of the one face and in
/// the other ([`lune_pole_rows`]). Every leg from such a point meets the
/// meridian edge again at its antipode, as far from the south pole, so
/// each end's distance is read twice the escalation off it, past any
/// rounding of the end's point: any reading of the end decides it. A
/// point at exactly the escalation width is no row: the meridian's span
/// ends at `π` as an `f64`, whose point lies `1.2e-16` short of the
/// pole, and a reading there is decided by that rounding.
#[test]
fn points_two_escalations_off_a_lunes_pole_vertex_read_on_their_side() {
    lune_pole_rows(2e-11);
}

/// The 90° lune of a revolved unit ball (poles on `y`) and its 270°
/// complement, at the band `(1e-12, 1e-11)`: points `d` off the north
/// pole read out of the one face and in the other.
fn lune_pole_rows(d: f64) {
    let disc = [(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)];
    let meridian = bulge_loop(
        disc.iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![meridian])
        .validate(tol())
        .unwrap();
    let band = geom_core::Band::new(1e-12, 1e-11).unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let (out, inside) = (
        Some(topo::FaceContainment::Out),
        Some(topo::FaceContainment::In),
    );
    for (deg, rows) in [
        (
            90.0_f64,
            vec![
                (Point3::new(0.0, 1.0, d), out),
                (Point3::new(0.0, -1.0, d), out),
                (Point3::new(-d, 1.0, 0.0), out),
            ],
        ),
        (
            270.0,
            vec![
                (Point3::new(-d, 1.0, 0.0), inside),
                (Point3::new(0.0, 1.0, -d), inside),
            ],
        ),
    ] {
        let lune: Body<f64> = revolve(&profile, axis, Revolution::Partial(deg.to_radians()), tol())
            .unwrap()
            .body
            .into_body();
        let face = lune
            .faces()
            .find(|(fk, _)| matches!(lune.face_surface(*fk), Ok(Surface::Sphere { .. })))
            .unwrap()
            .0;
        for (q, want) in rows {
            assert_eq!(
                topo::curved_face_containment(&lune, face, q, band),
                Ok(want),
                "{q:?} on the {deg}° lune, {d:e} off its pole"
            );
        }
    }
}

/// The dome — the quarter disc right of `y` and above `x` revolved about
/// `y` — through `angle` (a full turn where `None`), at `T`.
fn dome_by<T: Scalar>(angle: Option<f64>) -> Body<T> {
    let q = (core::f64::consts::PI / 8.0).tan();
    let pts = [(0.0, 0.0, 0.0), (1.0, 0.0, q), (0.0, 1.0, 0.0)];
    let meridian = bulge_loop(
        pts.iter()
            .map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b)))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![meridian])
        .validate(tol())
        .expect("the dome's profile");
    let revolution = angle.map_or(Revolution::Full, |a| Revolution::Partial(T::from_f64(a)));
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(T::zero(), T::zero()),
            dir: Vec2::new(T::zero(), T::one()),
        },
        revolution,
        tol(),
    )
    .expect("the dome revolves")
    .body
    .into_body()
}

/// **Points near the pole a dome's face leaves out read out, at `f64` and
/// at the certified scalar.** On the dome (the upper half ball) revolved
/// a full turn, a half turn and a degree, points `1e-4`, `1e-6` and
/// `1e-9` rad off the south pole at eight azimuths, off the seam's plane,
/// are out of every sphere face, at each offset clear of twice the band
/// (`1e-9` is read only at ε 1e-12). A point exactly ε off the pole in the
/// seam's plane is not one: every leg from it meets that plane's arc's
/// circle at the point itself, ε past the arc's end, which no enclosure
/// decides at that width. Every great circle through such a point passes near the north
/// pole, the faces' vertex at its antipode, which a place read by `atan2`
/// on its branch cut enclosed over a whole turn at `Interval`.
fn points_beside_a_domes_far_pole<T: Scalar>(scalar: &str) {
    let band = geom_core::Band::linear(tol()).unwrap();
    for angle in [None, Some(core::f64::consts::PI), Some(1f64.to_radians())] {
        let at_f64 = dome_by::<f64>(angle);
        let body = dome_by::<T>(angle);
        for (k, _) in at_f64.faces() {
            if !matches!(at_f64.face_surface(k), Ok(Surface::Sphere { .. })) {
                continue;
            }
            let face = same_face(&at_f64, k, &body);
            let clear = 2.0 * tol().k() * tol().eps();
            for (i, d) in (0..8).flat_map(|i| [1e-4_f64, 1e-6, 1e-9].map(move |d| (i, d))) {
                if d <= clear {
                    continue;
                }
                let az = f64::from(i) * core::f64::consts::FRAC_PI_4 + 0.3;
                let q = Point3::new(d.sin() * az.cos(), -d.cos(), d.sin() * az.sin());
                assert_eq!(
                    topo::curved_face_containment(&body, face, pt::<T>(q), band),
                    Ok(Some(topo::FaceContainment::Out)),
                    "{q:?} beside the south pole, dome revolved {angle:?}, at {scalar}"
                );
            }
        }
    }
}

#[test]
fn points_beside_a_domes_far_pole_read_out() {
    points_beside_a_domes_far_pole::<f64>("f64");
    points_beside_a_domes_far_pole::<geom_core::Interval>("Interval");
}

/// **A frustum's apex reads out of its cone face, and the body validates,
/// at `f64` and at the certified scalar.** Tier 3 reads a cone apex off
/// the face's boundary through the cone door (generators aimed at the
/// boundary from the apex), as it reads a sphere's pole; the frustum's
/// apex lies beyond its top rim.
fn a_frustums_apex<T: Scalar>(scalar: &str) {
    let profile = [
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.4, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ];
    let body = revolved::<T>(&profile);
    let at_f64 = revolved::<f64>(&profile);
    let (k, apex) = at_f64
        .faces()
        .find_map(|(k, _)| match at_f64.face_surface(k) {
            Ok(Surface::Cone(cone)) => {
                let apex = cone.apex();
                Some((k, apex))
            }
            _ => None,
        })
        .expect("the frustum's cone face");
    let face = same_face(&at_f64, k, &body);
    let band = geom_core::Band::linear(tol()).unwrap();
    assert_eq!(
        topo::curved_face_containment(&body, face, pt::<T>(apex), band),
        Ok(Some(topo::FaceContainment::Out)),
        "the apex at {scalar}"
    );
    assert_eq!(
        topo::validate_geometric_structural(&body, tol()),
        Ok(()),
        "the frustum at {scalar}"
    );
}

#[test]
fn a_frustums_apex_reads_out_and_it_validates() {
    a_frustums_apex::<f64>("f64");
    a_frustums_apex::<geom_core::Interval>("Interval");
}
