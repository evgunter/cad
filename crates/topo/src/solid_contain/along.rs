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
//! - a wall, a sphere and a cone are crossed twice, and the residual keeps
//!   one sign between the two, so the place half way does. A pair closer
//!   than the band reads apart is a tangent ray, and offers no crossing;
//! - a torus's are the turns the count was read at
//!   ([`super::torus_ray`]).
//!
//! **Each is asked of the other, and an order is one both show**
//! ([`OnSurfaces::past`]). Let the ray meet `A` at the sine `a` and `B` at
//! `b`, `g` apart along it, each root good to a rounding `δ` off its own
//! carrier.
//! - `A`'s place is off by `δ/a` along the ray, and stands `b·g` off `B`:
//!   that reading is good to `δ·b/a`, and to its own rounding `δ`.
//! - `B`'s is off by `δ/b`, and stands `a·g` off `A`: good to `δ·a/b`, and
//!   `δ`.
//!
//! One of the two ratios is at most one, so **one of the two readings is
//! good to `2δ`, and nothing here has to know which**: where both are past
//! `2δ` on one side, that one has its true sign, and it is the order. The
//! other alone can be wrong by many bands, so a decided reading beside one
//! that is not past `2δ` shows nothing, and neither do two that contradict
//! each other. `δ` is the posed reading's rounding budget at the lengths
//! read ([`OnSurfaces::charge`]).
//!
//! What is shown is to be definite too, so the larger of the two is past
//! the band. The smaller need not be: a ray that enters by a face it meets
//! at a thousandth and leaves a thousand bands on is still in band of that
//! face, and its two crossings are far apart.
//!
//! **An order not shown is no refusal**: the count sums the two, and the
//! sum is the same in either order
//! ([`crate::ray_walk::Crossings::first_count_as`]).
//!
//! **Two with no run go by their spans**, each its advance and the charge
//! offered with it: a spline's root, and a cone's whose side is not read.

use geom::Surface;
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

    /// **What rounding moves a distance off `run`'s carrier by, read at a
    /// place near `at`**: the posed reading's budget at the lengths it is
    /// read from ([`geom_core::tolerance::ROUNDING_BUDGET_UNITS`]).
    fn charge(&self, at: Value<T>, run: &Run<Value<T>>) -> Value<T> {
        let surface = self.body.proven_face(run.face).expect_described();
        let from_origin = |p: Point3<T>| super::value((p - Point3::origin()).norm());
        let carrier = match *surface {
            Surface::Cylinder { frame, radius } | Surface::Sphere { frame, radius } => {
                from_origin(frame.origin()) + super::value(radius.get())
            }
            Surface::Torus { frame, ring } => {
                let radii = ring.major_radius() + ring.minor_radius();
                from_origin(frame.origin()) + super::value(radii)
            }
            Surface::Plane { frame } | Surface::Cone { frame, .. } => from_origin(frame.origin()),
            // No crossing of these has a run.
            Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs { .. }
            | Surface::Approx { .. } => return Value::<T>::from_f64(self.band.escalate()),
        };
        let lengths = carrier + (self.line.0 - Point3::origin()).norm() + at.abs();
        let budget = geom_core::tolerance::ROUNDING_BUDGET_UNITS * geom_core::UNIT_ROUNDOFF;
        Value::<T>::from_f64(budget) * lengths
    }

    /// The margin that is past the band just where `reading` is past
    /// `charge`, or past the band where that is less.
    fn past_rounding(&self, reading: Value<T>, charge: Value<T>) -> Value<T> {
        let kept = Value::<T>::from_f64(self.band.escalate());
        reading - (kept - charge.min(kept))
    }

    /// The most, and the least, that `at` stands past a crossing of `on` by
    /// ([`Self::beyond`]); none where it stands for none.
    fn past_all(&self, at: Value<T>, on: &Runs<Value<T>>) -> Option<[Value<T>; 2]> {
        let read = on.iter().flatten().map(|run| self.beyond(at, run));
        read.map(|x| [x, x])
            .reduce(|[most, least], [x, _]| [most.max(x), least.min(x)])
    }

    /// **The margin of `a` before `b`** ([`OnRay::past`]), each its runs and
    /// its place, `a`'s far end and `b`'s near one, `slack` the charge along
    /// the ray that either was offered with.
    ///
    /// **An edge stands for a crossing of each of its faces**, and its ends
    /// hold both. So its near end is past `a` only where each of the two is,
    /// and what is said of a pair is said of `a` and each of them.
    fn order(
        &self,
        (a, far): (&Runs<Value<T>>, Value<T>),
        (b, near): (&Runs<Value<T>>, Value<T>),
        slack: Value<T>,
    ) -> Option<Margin<Value<T>>> {
        let off_b = self.past_all(far, b).map(|[most, _]| most);
        let off_a = self
            .past_all(near, a)
            .map(|[_, least]| Value::<T>::zero() - least);
        let charges = |on: &Runs<Value<T>>, at| {
            let on = on.iter().flatten();
            on.fold(Value::<T>::zero(), |sum, run| sum + self.charge(at, run))
        };
        // A root's own charge along the ray is no less off its carrier.
        let charge = charges(a, far) + charges(b, near) + slack;
        Some(Margin::of(match (off_b, off_a) {
            (Some(x), Some(y)) => x.min(y).max(self.past_rounding(x.max(y), charge)),
            // One is a place on no carrier read here, good to a rounding
            // along the ray.
            (Some(x), None) | (None, Some(x)) => {
                x.min((far - near).max(self.past_rounding(x, charge)))
            }
            (None, None) => return None,
        }))
    }
}

/// The crossings that a place on the ray stands for ([`Run`]).
type Runs<T> = [Option<Run<T>>; 2];

impl<T: Decide> OnRay<Value<T>, RayHit<Value<T>>, Waiting<Value<T>>> for OnSurfaces<'_, T> {
    /// **Definitely negative only where the ray makes `a` before `b`**, by
    /// the exact order of the two on the carriers as they are stored:
    /// - `a`'s place stands before `b` off `b`'s carrier, and `b`'s place
    ///   past `a` off `a`'s, each past `2δ`;
    /// - the larger of the two past the band.
    ///
    /// The module docs have the two lines that prove it. Where one of them
    /// is a place on no carrier read here (a corner, a spline's root), the
    /// other's carrier says it alone: the place stands past the band off it,
    /// or past its rounding where the two advances stand past the band apart.
    fn past(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        (b, of_b): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
    ) -> Margin<Value<T>> {
        self.order((&a.runs, of_a.1), (&b.runs, of_b.0), a.slack + b.slack)
            .unwrap_or_else(|| Margin::of(of_a.1 - of_b.0))
    }

    /// As [`Self::past`] reads the hit that a member may meet there.
    fn past_place(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        at: Value<T>,
        place: &Waiting<Value<T>>,
    ) -> Margin<Value<T>> {
        self.order((&a.runs, of_a.1), (&place.runs, at), a.slack)
            .unwrap_or_else(|| Margin::of(of_a.1 - at))
    }
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used)]

    use core::cmp::Ordering;

    use geom::{ConeSlope, Frame, Radius, RingTorus, Surface};
    use geom_brep::curve_face::line_quadric::{
        ConeRoots, WallRoots, line_cone_roots, line_sphere_roots, line_wall_roots,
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

    const KINDS: [&str; 4] = ["sphere", "cylinder", "cone", "torus"];

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A curved carrier about `+z` at the origin, and a ray's line that
    /// meets it at a stated sine beside a plane it meets steeply.
    #[derive(Clone, Copy, Debug)]
    struct Pose {
        kind: usize,
        /// The radius (a tube's, for the torus), and the spine's.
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
        let (u, v) = (rng.range(0.0, 6.28), rng.range(-1.4, 1.4));
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let up = Vec3::unit_z();
        let round = out * v.cos() + up * v.sin();
        let (p, normal) = match KINDS[kind] {
            "sphere" => (round * r, round),
            "cylinder" => (out * r + up * (v * r), out),
            "cone" => (out * r + up * (r / slope), (out - up * slope).normalize()),
            _ => (out * size.1 + round * r, round),
        };
        let (a, b) = normal.orthonormal_basis();
        let turn = rng.range(0.0, 6.28);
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

    /// `pose` as the walk reads it, `None` where its door offers no root by
    /// the one meant.
    fn orders<T: ScalarLanes<Value = T> + AtRestPolicy>(
        pose: &Pose,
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
            "cone" => Surface::Cone { frame, slope },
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
            origin: place(pose.q),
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

    /// **An order both surfaces show is the exact one**, of a crossing met
    /// at down to a millionth of a sine beside a plane's steep one, up to a
    /// kilometre from the ray's origin.
    ///
    /// Two readings that show less are counted beside it: the two advances
    /// in the wrong order past the band, and the shallow crossing's place
    /// off the plane alone, on the wrong side of it past the band. *Breaks
    /// if* either stands for the pair.
    #[test]
    fn an_order_both_surfaces_show_is_the_exact_one() {
        fn run<T: ScalarLanes<Value = T> + AtRestPolicy>(seed: u64, draws: usize) -> [usize; 4] {
            let mut rng = Rng::from_seed(seed);
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let body = crate::test_support_fixtures::prism::<T>(&square, 1.0, Tol::witness()).body;
            let (mut read, mut shown, mut advances, mut alone) = (0, 0, 0, 0);
            for i in 0..draws {
                let pose = pose(&mut rng, i % KINDS.len());
                let Some(got) = orders::<T>(&pose, &body) else {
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
                assert!(!negative(got.margins[wrong]), "{pose:?}");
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
            let turn = rng.range(0.0, 6.28);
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
                center: centre,
                radius,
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
