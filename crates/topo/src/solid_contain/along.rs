//! **Which of two crossings a ray makes first, read off the surfaces**
//! ([`OnSurfaces`]), for the running count
//! ([`crate::ray_walk::Crossings::first_count_as`]).
//!
//! A crossing's advance is where the ray meets its carrier to that
//! carrier's rounding *over the sine the ray meets it at*, so two advances
//! close together say nothing of their order where either meeting is
//! shallow. A place's distance off a carrier divides by nothing.
//!
//! **A [`Run`] says what that distance means along the ray**: the stretch
//! about one crossing that holds no other crossing of its carrier, and
//! whether the ray climbs off the carrier or into it there. On that
//! stretch a place lies past the crossing just where its distance has the
//! climb's sign, and off it, just where it is past the stretch's far end.
//! What bounds the stretch:
//! - a plane is crossed once, so nothing does;
//! - a wall (round or elliptic), a sphere, a spheroid and a cone are crossed twice, and the residual keeps
//!   one sign between the two, so the place half way does. A pair closer
//!   than the band reads apart is a tangent ray, and offers no crossing;
//! - a torus's are the turns the count was read at
//!   ([`super::torus_ray`]).
//!
//! **An order is read one of two ways** ([`OnSurfaces::order`]), by what
//! each crossing's place is good to. Let the ray meet `A` at the sine `a`
//! and `B` at `b`, `g` apart along it.
//!
//! **Along the ray, where the two levers together are within the rounding
//! reach `R`** (the geom-core README, "Re-posing, never charging"). An
//! advance is a quotient, its lever the lengths it is read from over the
//! sine, and one whose lever is `R` is good to the headroom `(K − 1)·ε`. So
//! two whose levers add up to no more than `R` are good to the headroom
//! together, and a gap read past `K·ε` is past `ε` and on its own side.
//! **An enclosure asks the lever too**, though its gap is a proof without
//! it: a box may order by its advances only what its members do, or it
//! answers by a ray that a member sets aside.
//!
//! **Off the carriers, where both places show it past the band.** Let a
//! root's place be good to `δ` off its own carrier, the rounding of a
//! distance read there included: a posed reading, which the admission rule
//! holds within the headroom.
//! - `A`'s place is off by `δ/a` along the ray, and stands `b·g` off `B`:
//!   that reading is good to `δ·b/a`.
//! - `B`'s is off by `δ/b`, and stands `a·g` off `A`: good to `δ·a/b`.
//!
//! One of the two ratios is at most one, so one of the two readings is good
//! to `δ` and, past the band, has its true sign. That is the order, and
//! nothing here has to know which reading it is. The other alone can be
//! wrong by many bands, so a decided reading beside one in band shows
//! nothing, and neither do two that contradict each other.
//!
//! **Either means is a proof by itself**, of the order on the carriers as
//! they are stored, so the two cannot show a pair in both orders. Where one
//! did, or either were wrong, `rows::an_order_that_is_shown_is_the_exact_one`
//! goes red: it holds both orders of each drawn pair to exact arithmetic.
//!
//! **An order not shown is no refusal**: the count sums the two, and the
//! sum is the same in either order
//! ([`crate::ray_walk::Crossings::first_count_as`]).
//!
//! **Two with no run go by their spans**, each its advance and the charge
//! offered with it: a spline's root, and a cone's whose side is not read.

use geom_core::{Band, Decide, Margin, Point3, Real as _, Sign};

use super::{RayHit, Value, Waiting};
use crate::entity::FaceKey;
use crate::ray_walk::OnRay;

/// **The stretch of a ray about one crossing of `face`'s carrier that holds
/// no other** (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Run<T> {
    pub(super) face: FaceKey,
    /// Whether the carrier's residual climbs along the ray there.
    pub(super) climbs: bool,
    /// Its ends, `None` where no other crossing bounds it.
    pub(super) from: Option<T>,
    pub(super) to: Option<T>,
}

impl<T> Run<T> {
    /// The run of a crossing on `face` between `from` and `to`, `chart` the
    /// sign its carrier's residual climbs at; none where that is not read.
    pub(super) fn about(face: FaceKey, chart: Sign, (from, to): Ends<T>) -> Option<Self> {
        (chart != Sign::Zero).then_some(Self {
            face,
            climbs: chart == Sign::Positive,
            from,
            to,
        })
    }
}

/// The two ends of a crossing's stretch ([`Run`]).
pub(super) type Ends<T> = (Option<T>, Option<T>);

/// The stretches about a carrier's two crossings at `ts`, in the order
/// given, parted half way.
pub(super) fn halves<T: Decide>(ts: [T; 2]) -> [Ends<T>; 2] {
    let half = geom::mid_param(ts[0], ts[1]);
    // The two stand definitely apart (module docs), so any scalar's own
    // place tells them.
    let first = match (ts[0].middle(), ts[1].middle()) {
        (Some(a), Some(b)) => a < b,
        _ => return [(None, None); 2],
    };
    let ends = [(None, Some(half)), (Some(half), None)];
    if first { ends } else { [ends[1], ends[0]] }
}

/// A ray's line, on the value channel, and the body whose surfaces the
/// order of its crossings is read off (module docs).
pub(crate) struct OnSurfaces<'a, T: geom_core::Real> {
    body: &'a crate::Body<T>,
    line: (Point3<Value<T>>, geom_core::Vec3<Value<T>>),
    band: Band,
}

impl<'a, T: geom_core::Real> OnSurfaces<'a, T> {
    /// For the crossings of `line` with faces of `body`.
    pub(crate) fn new(body: &'a crate::Body<T>, line: geom::Line<T>, band: Band) -> Self {
        Self {
            body,
            line: (
                line.origin.map(super::value),
                line.dir.get().map(super::value),
            ),
            band,
        }
    }

    /// **How far the ray at `at` stands past `run`'s crossing**: positive
    /// past it, negative before it, a distance off its carrier within the
    /// stretch and along the ray off it.
    fn beyond(&self, at: Value<T>, run: &Run<Value<T>>) -> Value<T> {
        let (q, d) = self.line;
        let surface = self.body.proven_face(run.face).expect_described();
        let off = geom_brep::implicit_residual(&surface.value_view(), q + d * at);
        let climb = if run.climbs {
            off
        } else {
            Value::<T>::zero() - off
        };
        let climb = run.to.map_or(climb, |to| climb.max(at - to));
        run.from.map_or(climb, |from| climb.min(at - from))
    }

    /// **How long a quotient the advance of `run`'s crossing is**, met at
    /// `at`: the lengths its root is read from over the sine the ray meets it
    /// at. They are the ray's origin's and the carrier's stored numbers, out
    /// to its radii, from the world's origin: a stored place is good to the
    /// rounding of its own coordinates, however near the other it stands.
    fn lever(&self, at: Value<T>, run: &Run<Value<T>>) -> Value<T> {
        let (q, d) = self.line;
        let surface = self
            .body
            .proven_face(run.face)
            .expect_described()
            .value_view();
        let far = |p: Point3<Value<T>>| (p - Point3::origin()).norm();
        let stored = surface
            .frame()
            .map_or_else(Value::<T>::zero, |frame| far(frame.origin()));
        let radii = surface
            .stored_extent()
            .iter()
            .fold(Value::<T>::zero(), |sum, stored| sum + stored.radii);
        let sine = d.dot(geom_brep::implicit_gradient(&surface, q + d * at));
        (far(q) + stored + radii) / sine.abs()
    }

    /// The most, and the least, that `at` stands past a crossing of `on` by
    /// ([`Self::beyond`]); none where it stands for none.
    fn past_all(&self, at: Value<T>, on: &Runs<Value<T>>) -> Option<[Value<T>; 2]> {
        let read = on.iter().flatten().map(|run| self.beyond(at, run));
        read.map(|x| [x, x])
            .reduce(|[most, least], [x, _]| [most.max(x), least.min(x)])
    }

    /// **The margin of `a` before `b`** ([`OnRay::past`]), each its runs and
    /// its place, `a`'s far end and `b`'s near one: by the advances where
    /// their levers allow it, else off the carriers.
    ///
    /// **An edge stands for a crossing of each of its faces**, and its ends
    /// hold both. So its near end is past `a` only where each of the two is,
    /// and what is said of a pair is said of `a` and each of them.
    fn order(
        &self,
        (a, far): (&Runs<Value<T>>, Value<T>),
        (b, near): (&Runs<Value<T>>, Value<T>),
    ) -> Option<Margin<Value<T>>> {
        let off_b = self.past_all(far, b).map(|[most, _]| most);
        let off_a = self
            .past_all(near, a)
            .map(|[_, least]| Value::<T>::zero() - least);
        let off = match (off_b, off_a) {
            (Some(x), Some(y)) => x.max(y),
            // One is a place on no carrier read here, good to a rounding
            // along the ray.
            (Some(x), None) | (None, Some(x)) => x,
            (None, None) => return None,
        };
        let longest = |on: &Runs<Value<T>>, at: Value<T>| {
            let on = on.iter().flatten();
            on.fold(at.abs(), |most, run| most.max(self.lever(at, run)))
        };
        let reach = self.band.rounding_reach_width().at::<Value<T>>();
        // Past the band just where the gap is, and the levers are within `R`
        // by the band.
        let along = (far - near).max(longest(a, far) + longest(b, near) - reach);
        Some(Margin::of(off.min(along)))
    }
}

/// The crossings that a place on the ray stands for ([`Run`]).
type Runs<T> = [Option<Run<T>>; 2];

impl<T: Decide> OnRay<Value<T>, RayHit<Value<T>>, Waiting<Value<T>>> for OnSurfaces<'_, T> {
    /// **Definitely negative only where the ray makes `a` before `b`**, by
    /// the exact order of the two on the carriers as they are stored
    /// (module docs). Where one of them is a place on no carrier read here
    /// (a corner, a spline's root), the other's carrier says it alone.
    fn past(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        (b, of_b): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
    ) -> Margin<Value<T>> {
        self.order((&a.runs, of_a.1), (&b.runs, of_b.0))
            .unwrap_or_else(|| Margin::of(of_a.1 - of_b.0))
    }

    /// As [`Self::past`] reads the hit that a member may meet there.
    fn past_place(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        at: Value<T>,
        place: &Waiting<Value<T>>,
    ) -> Margin<Value<T>> {
        self.order((&a.runs, of_a.1), (&place.runs, at))
            .unwrap_or_else(|| Margin::of(of_a.1 - at))
    }
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used)]

    use core::cmp::Ordering;

    use geom::{ConeSlope, Frame, Radius, RingTorus, SectionAxes, Surface};
    use geom_brep::curve_face::line_quadric::{
        ConeRoots, WallRoots, line_cone_roots, line_elliptic_roots, line_sphere_roots,
        line_wall_roots,
    };
    use geom_brep::{FaceSense, ScalarLanes};
    use geom_core::exact::Dyadic;
    use geom_core::k_stats::decide;
    use geom_core::{Band, Interval, Tol, UnitVec3, Vec3};
    use test_utils::fuzz::Rng;

    use super::super::SolidPointRead;
    use super::super::torus_ray::{Crossing, TorusRay};
    use super::*;
    use crate::construction::FaceSurface;
    use crate::props::AtRestPolicy;

    const KINDS: [&str; 5] = ["sphere", "cylinder", "elliptic", "cone", "torus"];

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A curved carrier about `+z` at the origin, and a ray's line that
    /// meets it at a stated sine beside a plane it meets steeply.
    #[derive(Clone, Copy, Debug)]
    struct Pose {
        kind: usize,
        /// The radius (a tube's, for the torus; the shorter semi-axis, for
        /// the elliptic wall), and the spine's (the longer).
        size: (f64, f64),
        slope: f64,
        q: Point3<f64>,
        d: UnitVec3<f64>,
        /// The carrier's crossing, before any root is read.
        met: f64,
        plane: (Point3<f64>, Vec3<f64>),
    }

    /// The crossing leans `sine` off the carrier `back` along the ray, and
    /// the plane stands `gap` past it. Half the poses are of large carriers
    /// met far out and shallow, where a root is placed worst.
    fn pose(rng: &mut Rng, kind: usize) -> Pose {
        let far = rng.range(0.0, 1.0) < 0.5;
        let side = |rng: &mut Rng| if rng.range(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
        let r = rng.log_uniform(if far { 1e2 } else { 1e-1 }, 1e3);
        let size = (r, r * rng.log_uniform(1.1, 4.0));
        let slope = rng.log_uniform(0.2, 3.0);
        let (u, v) = (rng.range(0.0, core::f64::consts::TAU), rng.range(-1.4, 1.4));
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let up = Vec3::unit_z();
        let round = out * v.cos() + up * v.sin();
        let (p, normal) = match KINDS[kind] {
            "sphere" => (round * r, round),
            "cylinder" => (out * r + up * (v * r), out),
            "elliptic" => (
                Vec3::new(r * u.cos(), size.1 * u.sin(), v * r),
                Vec3::new(u.cos() / r, u.sin() / size.1, 0.0).normalize(),
            ),
            "cone" => (out * r + up * (r / slope), (out - up * slope).normalize()),
            _ => (out * size.1 + round * r, round),
        };
        let (a, b) = normal.orthonormal_basis();
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let sine = rng.log_uniform(1e-6, if far { 1e-4 } else { 1e-1 }) * side(rng);
        let d = UnitVec3::along(a * turn.cos() + b * turn.sin() + normal * sine);
        let back = rng.log_uniform(if far { 1e2 } else { 1e-2 }, 1e3);
        // No farther than the carrier's own next turn (`orders`).
        let most = if far { 1e2 } else { 1e-3 / band().escalate() };
        let gap = band().escalate() * rng.log_uniform(1e-1, most) * side(rng);
        let p = Point3::origin() + p;
        let steep = loop {
            let n = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            )
            .normalize();
            if n.dot(d.get()).abs() > 0.2 {
                break n;
            }
        };
        Pose {
            kind,
            size,
            slope,
            q: p - d.get() * back,
            d,
            met: back,
            plane: (p + d.get() * gap, steep),
        }
    }

    /// The side of the carrier the ray is on where it meets the plane,
    /// exactly: the plane is met at `num/den`, and the carrier's form is
    /// homogeneous, of even degree, in the place's coordinates over `den`.
    fn side_at_the_plane(pose: &Pose) -> Ordering {
        let d = |x: f64| Dyadic::of(x).unwrap();
        let square = |x: &Dyadic| x.times(x);
        let three = |p: [f64; 3]| p.map(d);
        let (q, dir) = (three([pose.q.x, pose.q.y, pose.q.z]), pose.d.get());
        let dir = three([dir.x, dir.y, dir.z]);
        let (o, n) = pose.plane;
        let (o, n) = (three([o.x, o.y, o.z]), three([n.x, n.y, n.z]));
        let dot = |f: &dyn Fn(usize) -> Dyadic| f(0).plus(&f(1)).plus(&f(2));
        let num = dot(&|i| o[i].minus(&q[i]).times(&n[i]));
        let den = dot(&|i| dir[i].times(&n[i]));
        let at: [Dyadic; 3] = core::array::from_fn(|i| q[i].times(&den).plus(&dir[i].times(&num)));
        let across = square(&at[0]).plus(&square(&at[1]));
        let up = square(&at[2]);
        let r = square(&d(pose.size.0).times(&den));
        match KINDS[pose.kind] {
            "sphere" => across.plus(&up).minus(&r),
            "cylinder" => across.minus(&r),
            "elliptic" => {
                let [a, b] = [pose.size.0, pose.size.1].map(|x| square(&d(x)));
                let (x, y) = (square(&at[0]).times(&b), square(&at[1]).times(&a));
                x.plus(&y).minus(&a.times(&b).times(&square(&den)))
            }
            "cone" => across.minus(&up.times(&square(&d(pose.slope)))),
            _ => {
                let spine = square(&d(pose.size.1).times(&den));
                let sum = across.plus(&up).plus(&spine).minus(&r);
                square(&sum).minus(&spine.times(&across).times(&Dyadic::int(4)))
            }
        }
        .sign()
    }

    /// What is read of a pose: the carrier's crossing, whether the ray
    /// climbs there, the plane's advance, and each order's margin, with the
    /// one reading of it taken at the carrier's crossing alone.
    struct Orders<T> {
        carrier: (T, bool, Ends<T>),
        plane: T,
        /// The carrier first, and the plane first.
        margins: [Margin<T>; 2],
        at_the_carrier: T,
    }

    /// `pose` as the walk reads it, its ray's origin off by `moved`; `None`
    /// where its door offers no root by the one meant.
    fn orders<T: ScalarLanes<Value = T> + AtRestPolicy>(
        pose: &Pose,
        moved: Vec3<T>,
        body: &crate::Body<T>,
    ) -> Option<Orders<T>> {
        let l = T::from_f64;
        let tol = Tol::witness();
        let place = |p: Point3<f64>| p.map(l);
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let slope = ConeSlope::fixture(pose.slope);
        let curved = match KINDS[pose.kind] {
            "sphere" => Surface::Sphere {
                frame,
                radius: Radius::fixture(pose.size.0, tol),
            },
            "cylinder" => Surface::Cylinder {
                frame,
                radius: Radius::fixture(pose.size.0, tol),
            },
            "elliptic" => Surface::EllipticCylinder {
                frame,
                section: SectionAxes::new(
                    Radius::fixture(pose.size.0, tol),
                    Radius::fixture(pose.size.1, tol),
                ),
            },
            "cone" => Surface::Cone(geom::Cone::at_apex(frame, slope)),
            _ => Surface::Torus {
                frame,
                ring: RingTorus::fixture(pose.size.1, pose.size.0, tol),
            },
        };
        let (o, n) = pose.plane;
        let flat = Surface::Plane {
            frame: Frame::new(o, n, n.orthonormal_basis().0),
        };
        let lifted = |s: &Surface<f64>| s.fixture_at::<T>(geom_core::lift::Stated(T::from_f64));
        let mut body = body.clone();
        let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).take(2).collect();
        for (&face, surface) in faces.iter().zip([&curved, &flat]) {
            body.set_face_surface_unvouched_for_tests(
                face,
                FaceSurface::New {
                    surface: lifted(surface),
                    sense: FaceSense::ALONG,
                },
            )
            .unwrap();
        }
        let line = geom::Line {
            origin: place(pose.q) + moved,
            dir: pose.d.fixture_at(l),
        };
        let axis = geom::Line {
            origin: place(Point3::origin()),
            dir: UnitVec3::exact_z(),
        };
        let (r, spine, reach) = (l(pose.size.0), l(pose.size.1), l(1e4));
        let two = |ts: [T; 2]| {
            let climbs = [Sign::Negative, Sign::Positive];
            ts.into_iter()
                .zip(climbs)
                .zip(halves(ts))
                .map(|((t, c), e)| (t, c, e))
                .collect()
        };
        let found: Vec<(T, Sign, Ends<T>)> = match KINDS[pose.kind] {
            "sphere" => match line_sphere_roots(line, axis.origin, r, band()).ok()? {
                WallRoots::Two(ts) => two(ts),
                _ => return None,
            },
            "cylinder" => match line_wall_roots(line, axis, r, reach, band()).ok()? {
                WallRoots::Two(ts) => two(ts),
                _ => return None,
            },
            "elliptic" => {
                let Surface::EllipticCylinder { frame, section } = lifted(&curved) else {
                    unreachable!("the wall drawn")
                };
                match line_elliptic_roots(line, (&frame, section), reach, band()).ok()? {
                    WallRoots::Two(ts) => two(ts),
                    _ => return None,
                }
            }
            "cone" => {
                let cone = (axis, ConeSlope::fixture(l(pose.slope)));
                match line_cone_roots(line, cone, (l(-1e4), l(1e4)), band())
                    .ok()?
                    .ok()?
                {
                    // The walk reads the incidence there; here the pose says it.
                    ConeRoots::Two(ts) => {
                        let ts = ts.map(|(t, _)| t);
                        let climb = pose.d.get().dot(geom_brep::implicit_gradient(
                            &curved,
                            pose.q + pose.d.get() * pose.met,
                        ));
                        let chart = if climb > 0.0 {
                            Sign::Positive
                        } else {
                            Sign::Negative
                        };
                        ts.into_iter()
                            .zip(halves(ts))
                            .map(|(t, e)| (t, chart, e))
                            .collect()
                    }
                    _ => return None,
                }
            }
            _ => TorusRay {
                line,
                torus: axis,
                major_radius: spine,
                minor_radius: r,
            }
            .crossings(band())
            .ok()?
            .into_iter()
            .map(|Crossing { t, chart, ends }| (t, chart, ends))
            .collect(),
        };
        // The root meant, held well inside its own stretch.
        let near = |t: T| (t.middle().unwrap_or(f64::INFINITY) - pose.met).abs();
        let (t, chart, ends) = found
            .into_iter()
            .min_by(|a, b| near(a.0).total_cmp(&near(b.0)))?;
        let clear = |end: Option<T>| end.is_none_or(|end| near(end) > 4e-3);
        if near(t) > 1e-3 || !clear(ends.0) || !clear(ends.1) {
            return None;
        }
        let (o, n) = (place(o), n.map(l));
        let denom = line.dir.get().dot(n);
        let at = (T::zero() - geom::plane_offset(o, n, line.origin)) / denom;
        let steep = if pose.d.get().dot(pose.plane.1) > 0.0 {
            Sign::Positive
        } else {
            Sign::Negative
        };
        let hit = |face, t, run| RayHit::crossing(face, t, T::zero(), 1).on([run, None]);
        let a = hit(faces[0], t, Run::about(faces[0], chart, ends));
        let b = hit(faces[1], at, Run::about(faces[1], steep, (None, None)));
        let along = OnSurfaces::new(&body, line, band());
        let (of_a, of_b) = ((&a, (t, t)), (&b, (at, at)));
        Some(Orders {
            carrier: (t, chart == Sign::Positive, ends),
            plane: at,
            margins: [
                OnRay::past(&along, of_a, of_b),
                OnRay::past(&along, of_b, of_a),
            ],
            at_the_carrier: along.beyond(t, &b.runs[0].unwrap()),
        })
    }

    fn negative<T: Decide>(margin: Margin<T>) -> bool {
        matches!(
            decide(SolidPointRead::Order, margin, band()),
            Ok(Sign::Negative)
        )
    }

    /// **An order that is shown is the exact one**, of a crossing met
    /// at down to a millionth of a sine beside a plane's steep one, up to a
    /// kilometre from the ray's origin.
    ///
    /// Two readings that show less are counted beside it: the two advances
    /// in the wrong order past the band, and the shallow crossing's place
    /// off the plane alone, on the wrong side of it past the band. *Breaks
    /// if* either stands for the pair.
    #[test]
    fn an_order_that_is_shown_is_the_exact_one() {
        fn run<T: ScalarLanes<Value = T> + AtRestPolicy>(seed: u64, draws: usize) -> [usize; 4] {
            let mut rng = Rng::from_seed(seed);
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let body = crate::test_support_fixtures::prism::<T>(&square, 1.0, Tol::witness()).body;
            let (mut read, mut shown, mut advances, mut alone) = (0, 0, 0, 0);
            for i in 0..draws {
                let pose = pose(&mut rng, i % KINDS.len());
                let Some(got) = orders::<T>(&pose, Vec3::zero(), &body) else {
                    continue;
                };
                read += 1;
                let (t, climbs, _) = got.carrier;
                // The carrier is met first where the plane finds the ray on
                // the side it climbs to.
                let carrier_first = match side_at_the_plane(&pose) {
                    Ordering::Greater => climbs,
                    Ordering::Less => !climbs,
                    Ordering::Equal => continue,
                };
                let [right, wrong] = if carrier_first { [0, 1] } else { [1, 0] };
                assert!(
                    !negative(got.margins[wrong]),
                    "the order that is not: {pose:?}"
                );
                let ordered = negative(got.margins[right]);
                shown += usize::from(ordered);
                let past = [t - got.plane, got.plane - t].map(Margin::of);
                advances += usize::from(negative(past[wrong]));
                let lone = if carrier_first {
                    got.at_the_carrier
                } else {
                    T::zero() - got.at_the_carrier
                };
                alone += usize::from(negative(Margin::of(T::zero() - lone)));
            }
            [read, shown, advances, alone]
        }
        let [read, shown, advances, alone] = run::<f64>(0xa10e, 12_000);
        println!(
            "{read} pairs: {shown} shown, {advances} by the advances wrong, {alone} alone wrong"
        );
        assert!(shown > 100, "{shown}");
        // At a wider band no root stands a band off where it is placed.
        if band().escalate() <= 1e-8 {
            assert!(advances > 0 && alone > 0, "{advances} and {alone}");
        }
        let [read, shown, ..] = run::<Interval>(0xa10f, 2_000);
        println!("boxed: {read} pairs, {shown} shown");
        assert!(shown > 20, "{shown}");
    }

    /// **An order shown over a box is the exact one at each of its members**:
    /// the pairs of the row above, each over a box of its ray's origin and at
    /// members drawn from it. *Breaks if* a gap between two enclosures is
    /// read as more than they hold.
    #[test]
    fn an_order_shown_over_a_box_is_every_members_exact_one() {
        let mut rng = Rng::from_seed(0xa111);
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let body =
            crate::test_support_fixtures::prism::<Interval>(&square, 1.0, Tol::witness()).body;
        let (mut read, mut shown, mut judged) = (0, 0, 0);
        for i in 0..3_000 {
            let pose = pose(&mut rng, i % KINDS.len());
            let half = band().escalate() * rng.log_uniform(1e-5, 1e2);
            let wide = Interval::from_bounds(-half, half);
            let Some(got) = orders(&pose, Vec3::new(wide, wide, wide), &body) else {
                continue;
            };
            read += 1;
            let said = got.margins.map(negative);
            if said == [false; 2] {
                continue;
            }
            shown += 1;
            for _ in 0..8 {
                let mut off = || half * [-1.0, 1.0, rng.range(-1.0, 1.0)][rng.below(3)];
                let moved = Vec3::new(off(), off(), off());
                // A rounding of the sum may leave the box by an ulp of `q`.
                let q = pose.q + moved;
                let held = |q: f64, from: f64| (q - from).abs() <= half;
                if !(held(q.x, pose.q.x) && held(q.y, pose.q.y) && held(q.z, pose.q.z)) {
                    continue;
                }
                let one = Pose { q, ..pose };
                let carrier_first = match side_at_the_plane(&one) {
                    Ordering::Greater => got.carrier.1,
                    Ordering::Less => !got.carrier.1,
                    Ordering::Equal => continue,
                };
                judged += 1;
                assert_eq!(said, [carrier_first, !carrier_first], "{one:?} in {half}");
            }
        }
        println!("{read} pairs over a box: {shown} shown, {judged} members");
        assert!(shown > 40 && judged > 100, "{shown} and {judged}");
    }

    /// **The walk counts by the order the surfaces show**: from inside a
    /// block, a ray leaves by its top and only then meets a large ball it
    /// leans barely past a touch into, so it reads `In` or nothing. *Breaks if* the count
    /// goes by the advances, which put the ball first on some of these
    /// rays, past the band, and read `Out`.
    #[test]
    fn a_ray_counts_a_steep_exit_before_a_shallow_entry_past_it() {
        let tol = Tol::witness();
        let side = 1e3;
        let square = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
        let block = crate::test_support_fixtures::prism::<f64>(&square, side, tol);
        let top = block.top_face;
        let round = block
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| f != top && !crate::side_reader::meet(&block.body, f, top))
            .unwrap();
        let lid = geom_brep::PlaneDesc {
            origin: Point3::new(0.0, 0.0, side),
            normal: Vec3::unit_z(),
        };
        let mut rng = Rng::from_seed(0xa110);
        let (mut read, mut misplaced) = (0, 0);
        for _ in 0..6_000 {
            let q = Point3::new(
                rng.range(0.3, 0.7),
                rng.range(0.3, 0.7),
                rng.range(0.1, 0.9),
            );
            let q = Point3::origin() + (q - Point3::origin()) * side;
            let d = UnitVec3::along(Vec3::new(rng.range(-0.1, 0.1), rng.range(-0.1, 0.1), 1.0));
            let leaves = (side - q.z) / d.get().z;
            let radius = rng.log_uniform(3e2, 1e3);
            let gap = band().escalate() * rng.log_uniform(1e-1, 1e2);
            let (a, b) = d.get().orthonormal_basis();
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let lean = (2.0 * band().escalate() / radius).sqrt() * rng.log_uniform(1.01, 5.0);
            let normal = a * turn.cos() + b * turn.sin() - d.get() * lean;
            let centre = q + d.get() * (leaves + gap) - normal.normalize() * radius;
            let line = geom::Line { origin: q, dir: d };
            let Ok(WallRoots::Two(ts)) = line_sphere_roots(line, centre, radius, band()) else {
                continue;
            };
            // Whether the ray is still outside the ball at the top, exactly.
            let of = |x: f64| Dyadic::of(x).unwrap();
            let (num, den) = (of(side).minus(&of(q.z)), of(d.get().z));
            let square = |x: Dyadic| x.times(&x);
            let far = [
                (q.x, d.get().x, centre.x),
                (q.y, d.get().y, centre.y),
                (q.z, d.get().z, centre.z),
            ]
            .map(|(q, d, c)| square(of(q).minus(&of(c)).times(&den).plus(&of(d).times(&num))));
            let far = far[0].plus(&far[1]).plus(&far[2]);
            if far.minus(&square(of(radius).times(&den))).sign() != Ordering::Greater {
                continue;
            }
            let mut body = block.body.clone();
            let frame = Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
            let surface = Surface::Sphere {
                frame,
                radius: Radius::fixture(radius, tol),
            };
            let sense = FaceSense::ALONG;
            body.set_face_surface_unvouched_for_tests(round, FaceSurface::New { surface, sense })
                .unwrap();
            let ball = super::super::FaceGeo::Sphere {
                globe: super::super::Globe::Sphere {
                    center: centre,
                    radius,
                },
                representative: round,
                sense,
            };
            let geos = [(top, super::super::FaceGeo::Plane(lid)), (round, ball)];
            let faces = super::super::RayFaces::every(&geos);
            let reach = super::super::selection_ball(&body, &[top], q, band()).unwrap();
            let got = super::super::cast_ray(&body, &faces, reach, d, band());
            assert!(
                !matches!(got, Ok(Some(crate::stands::Strict::Out) | None)),
                "{q:?} {d:?} {centre:?} {radius}: {got:?}"
            );
            read += usize::from(got.is_ok());
            misplaced += usize::from(ts[0] - leaves < -band().escalate());
        }
        println!("{read} read, {misplaced} with the ball placed first");
        assert!(read > 100, "{read}");
        // At a wider band no root stands a band off where it is placed.
        if band().escalate() <= 1e-8 {
            assert!(misplaced > 0);
        }
    }
}
