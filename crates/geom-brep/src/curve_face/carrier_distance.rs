//! **A point's distance from a surface carrier, and a run of a curve
//! certified on one.**
//!
//! [`distance`] is a point's signed distance from the carrier, with its
//! foot and the unit normal there, on the carriers that have one in
//! closed form: a plane, a sphere, a cylinder and a ring torus. ρ is the
//! carrier's reach ([`reach`]), the distance from it to its medial axis:
//! a sphere's or a cylinder's radius, a ring torus's `min(r, R − r)`, and
//! no bound on a plane. Within ρ of the carrier the distance is smooth,
//! and its second derivative along any unit direction is at most
//! `1/(ρ − |dist|)`.
//!
//! [`run_on`] ([`run_within`]) is the curve × face lane's reading of "a run everywhere
//! decided on the other object", the premise of the end rule
//! ([`crate::curve_pair::Span::place_root`]).

use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::k_stats::{self, AttemptEnd, Ended, Unanswered, decide};
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};

use crate::curve_pair::MeetFault;

/// A carrier's reach ρ, the distance from it to its medial axis (module
/// docs).
#[derive(Clone, Copy, Debug)]
pub enum MedialDistance<T> {
    /// The distance to the medial axis.
    Bounded(T),
    /// A plane's: it has no medial axis, and its level sets do not bend.
    Unbounded,
}

/// The carrier's reach; `None` for a kind with no distance here.
pub fn reach<T: Real>(surface: &geom::Surface<T>) -> Option<MedialDistance<T>> {
    match *surface {
        geom::Surface::Sphere { radius, .. } | geom::Surface::Cylinder { radius, .. } => {
            Some(MedialDistance::Bounded(radius.get()))
        }
        geom::Surface::Torus { ring, .. } => Some(MedialDistance::Bounded(
            ring.minor_radius()
                .min(ring.major_radius() - ring.minor_radius()),
        )),
        geom::Surface::Plane { .. } => Some(MedialDistance::Unbounded),
        // A sheet's medial axis reaches its apexes, and no distance to
        // it is written yet.
        geom::Surface::Cone { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
}

/// **A point's signed distance from the carrier, its foot on it, and the
/// unit normal there** (the distance's gradient),
/// posed well-conditioned (standing claim 1, `[simple.conditioned]`) and
/// then read as exact: every quantity from `q − origin`, the surface's
/// stored origin; an axis's offset as `|e × n|` and its direction as
/// `n × (e × n)`, never `e − (e·n)n`, which cancels far along it; and the
/// foot from `q` itself, `q − n̂·dist`, never `centre + w·(R/|w|)`, which
/// rounds at the centre's scale however near `q` lies.
pub fn distance<T: Real>(
    surface: &geom::Surface<T>,
    q: Point3<T>,
) -> Option<(T, Point3<T>, Vec3<T>)> {
    // The foot along the unit normal through `q`, from a vector along it.
    let read = |along: Vec3<T>, dist: T| {
        let n = along.normalize();
        Some((dist, q - n * dist, n))
    };
    match *surface {
        geom::Surface::Sphere { frame, radius, .. } => {
            let w = q - frame.origin();
            read(w, w.norm() - radius.get())
        }
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let across = e.cross(n);
            read(n.cross(across), across.norm() - radius.get())
        }
        geom::Surface::Torus { frame, ring } => {
            let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let (h, across) = (e.dot(n), e.cross(n));
            let rho = across.norm();
            let dist = ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius;
            // Along `(ρ − R)·ô + h·n`, `ô` the axis offset's direction.
            read(
                n.cross(across).normalize() * (rho - major_radius) + n * h,
                dist,
            )
        }
        geom::Surface::Plane { frame, .. } => {
            let n = frame.axis_unit().get();
            read(n, (q - frame.origin()).dot(n))
        }
        geom::Surface::Cone { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
}

/// **A bound on the second derivative of the distance along a curve,
/// over a piece** ([`piece_range`]'s `curl`): `1/(ρ − |dist(m)| − ℓ)` for
/// the surface's level sets, where `off_axis` reads that gap decided
/// positive (the piece keeps clear of the medial axis), plus the curve's
/// own curvature `bend`; on a plane, whose level sets are flat, `bend`
/// alone. `None` where the piece is not read clear of the axis, and
/// where `bend` is no finite length (a spline's crease or cusp).
pub fn piece_curl<T: Real>(
    rho: MedialDistance<T>,
    bend: T,
    dist: T,
    ell: T,
    off_axis: impl FnOnce(T) -> bool,
) -> Option<T> {
    match rho {
        _ if !geom_core::is_finite_length(bend) => None,
        MedialDistance::Unbounded => Some(bend),
        MedialDistance::Bounded(rho) => {
            let axis_gap = rho - dist.abs() - ell;
            off_axis(axis_gap).then(|| T::one() / axis_gap + bend)
        }
    }
}

/// The distance's derivative along a curve, in magnitude: the unit
/// normal at the foot against the curve's unit tangent.
pub fn slope_along<T: Real>(normal: Vec3<T>, tangent: Vec3<T>) -> T {
    (normal.dot(tangent) / tangent.norm()).abs()
}

/// **The range of `|dist|` over a piece of a curve**, the least it can be
/// and the greatest: the one home of the bound, read below by a reader
/// that clears a piece past a width and above by one that certifies a
/// piece within one. The piece reaches at most `ell` metres along the
/// curve from its middle, where the distance is `dist` and its
/// derivative along the curve `slope` ([`slope_along`]). Two bounds, the
/// tighter taken at each end:
///
/// - `|dist| ∓ ell`, since the distance is 1-Lipschitz;
/// - with `curl` a bound on the distance's second derivative along the
///   curve over the piece ([`piece_curl`]), `|dist| ∓ (ell·slope +
///   ell²·curl/2)`.
///
/// At `Interval`, a `curl` unbounded above leaves the second bound
/// unbounded, which the tighter-of drops.
pub fn piece_range<T: Real>(dist: T, slope: T, ell: T, curl: Option<T>) -> (T, T) {
    let at = dist.abs();
    let (lo, hi) = (at - ell, at + ell);
    match curl {
        Some(curl) => {
            let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.5);
            (lo.max(at - swing), hi.min(at + swing))
        }
        None => (lo, hi),
    }
}

/// **A run of a carrier, by the parameters of its two ends**, told apart
/// by what the reader holds of them and not by which is the lesser.
#[derive(Clone, Copy, Debug)]
pub struct Run<T> {
    /// Where the reader already holds the carrier on the object: a root,
    /// or the far end of a meeting's own run.
    pub root: T,
    /// The end the reader asks about.
    pub end: T,
}

impl<T: Real> Run<T> {
    /// The run's parameters, ascending.
    pub(super) fn ascending(self) -> (T, T) {
        super::ascending((self.root, self.end))
    }
}

/// The question whether an end of a run is decided off the object
/// ([`run_within_reading`]), read end first and then root: `Positive`
/// where one is, whichever side it lies on.
const END_RUN_OFF: &str = "curve_face_end_run_off";

/// The most pieces [`walk_pieces`] reads of a run before it answers with
/// what it found. No line's run on a plane, a cylinder, a sphere or a cone
/// reaches that walk ([`line_run`]). A conic's or a spline's does, and a
/// line's on a torus.
const RUN_BUDGET: usize = 64;

/// The meter a refusal names where a root's place turns on a run read
/// [`RunReading::Uncertified`] with no diagnosis.
pub(super) const END_RUN_BUDGET: &str = "curve_face_end_run_budget";

/// **Whether every point of `carrier` over `run` is decided on
/// `surface`**: within the band's zero of it ([`run_within`], by the
/// surface's [`distance`] and [`reach`]). `false` on a surface with no
/// distance here (a spline, and a cone but for a line's run). Both of the run's ends are read, so
/// `run.root` need not be held on the surface.
pub fn run_on<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    reading(surface, carrier, run, &[run.end, run.root], band) == RunReading::On
}

/// **What a run of a carrier reads against a surface** ([`run_reading`]),
/// as the walk of its pieces found it within [`RUN_BUDGET`] pieces
/// ([`walk_pieces`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunReading {
    /// Every piece of the run certified within the band's zero of the
    /// surface: the end rule's certificate.
    On,
    /// A point the walk read decided past the band's zero, either side.
    /// Also a run with an end in the band's gap that the walk did not
    /// certify, read as not joined, which decides nothing about the run
    /// ([`run_within_reading`]).
    Off,
    /// No point found off, and the run not certified: a point read in the
    /// band's gap (with its diagnosis), a point with no distance, or the
    /// budget spent (`None`).
    Uncertified(Option<geom_core::Indeterminate>),
    /// The surface has no distance here (a spline, and a cone but for a
    /// line's run): no run is read, and an end rule reads its chords alone, as it always has
    /// there.
    Unread,
}

/// **[`run_on`], three ways** ([`RunReading`]): what an end rule owes an
/// end turns on it, a meeting where the run is on, none where it is
/// decided off, and a refusal where it is neither.
///
/// `run.root` is held on the surface ([`Run`]), and a line's run on a
/// plane, a cylinder, a sphere or a cone rests on that ([`line_run`]): the root's
/// own point is not read, so a root enclosed over a long stretch of a line
/// at a shallow tilt is joined as the exact root is. Any other run reads it.
pub fn run_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    let ends = [run.end, run.root];
    let read = if reads_as_a_line(surface, carrier) {
        &ends[..1]
    } else {
        &ends[..]
    };
    reading(surface, carrier, run, read, band)
}

/// A run read at `ends` and then between them, by [`line_run`] where that
/// reads it and by its pieces where not.
fn reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    ends: &[T],
    band: Band,
) -> RunReading {
    let dist = |q| height(surface, q);
    let line = |open| line_run(surface, carrier, (run, ends), open, band);
    match reach(surface) {
        Some(rho) => {
            let walked = || walk_pieces(dist, rho, carrier, run.ascending(), band);
            let pieces = |open| line(open).unwrap_or_else(walked);
            ends_then(dist, carrier, ends, pieces, band)
        }
        None if reads_as_a_line(surface, carrier) => {
            let pieces = |open| line(open).unwrap_or(Pieces::Neither(open));
            ends_then(dist, carrier, ends, pieces, band)
        }
        None => RunReading::Unread,
    }
}

/// Whether a run of `carrier` on `surface` is one [`line_run`] reads: a
/// line's on a plane, a cylinder, a sphere or a cone.
fn reads_as_a_line<T: Real>(surface: &geom::Surface<T>, carrier: &geom::Curve3<T>) -> bool {
    carrier.as_line().is_some()
        && matches!(
            surface,
            geom::Surface::Plane { .. }
                | geom::Surface::Cylinder { .. }
                | geom::Surface::Sphere { .. }
                | geom::Surface::Cone { .. }
        )
}

/// **A line's run between two ends on a plane, a cylinder, a sphere or a
/// cone**: `None` for any other carrier or surface ([`reads_as_a_line`]).
/// No end is off, and `open` is the reading of one in the band's gap.
/// `ends` are the ends the reader read; a root not among them is held on
/// the surface ([`run_reading`]).
///
/// The signed distance from each of these surfaces, from a cone's one
/// nappe, is convex along a straight line, so over a run it is greatest at
/// an end and least at one point ([`Stretch::read`]; an end, on a plane).
fn line_run<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (run, ends): (Run<T>, &[T]),
    open: Option<geom_core::Indeterminate>,
    band: Band,
) -> Option<Pieces> {
    use super::line_quadric::{sphere_approach, wall_approach};
    let line = carrier.as_line()?;
    let dist = |t: T| height(surface, carrier.eval(t)).map(|(dist, _)| dist);
    let root_dist = if ends.len() > 1 {
        dist(run.root)?
    } else {
        T::zero()
    };
    let (approach, radius) = match *surface {
        geom::Surface::Plane { .. } => return Some(as_the_ends(open)),
        geom::Surface::Cylinder { frame, radius, .. } => {
            let axis = geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            (wall_approach(line, axis, run.ascending()), radius.get())
        }
        geom::Surface::Sphere { frame, radius, .. } => (
            sphere_approach(line, frame.origin(), run.ascending()),
            radius.get(),
        ),
        geom::Surface::Cone {
            frame, half_angle, ..
        } => {
            let axis = geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            let cone = ConeLine::new(line, axis, half_angle.get());
            return cone_run(&cone, &dist, (run, root_dist), open, band);
        }
        _ => return None,
    };
    let slope = |t: T| {
        height(surface, carrier.eval(t)).map_or_else(crate::implicit::poison, |(_, normal)| {
            normal.dot(line.dir.get())
        })
    };
    Some(
        Stretch {
            run,
            root_dist,
            end_dist: dist(run.end)?,
            free: approach.free,
            least: approach.least - radius,
        }
        .read(slope, || None, open, band),
    )
}

/// **A stretch of a line's run along which its signed distance from a
/// surface is convex** ([`line_run`]).
struct Stretch<T> {
    run: Run<T>,
    /// The distance at the stretch's root: zero where the root is held on
    /// the surface and not read.
    root_dist: T,
    /// The distance at its end.
    end_dist: T,
    /// The parameter where the whole line's distance is least, wherever
    /// the stretch stands: no finite number where the line is not read as
    /// having one.
    free: T,
    /// The distance at the stretch's point nearest `free`.
    least: T,
}

impl<T: Decide> Stretch<T> {
    /// **What the stretch reads, neither end off.** It is off where its
    /// least point is (`curve_face_end_run_at`), and as its ends are where
    /// that point is on. A root enclosed widely can read that point in the
    /// gap, and the stretch is as its ends are there too where:
    ///
    /// - `free` is decided to one side of both the root and the end
    ///   (`curve_face_end_run_nearest`), the distance being monotone
    ///   between them;
    /// - or the whole line's least distance, `lowest`, is no less than the
    ///   band's zero under the surface.
    ///
    /// A line with no `free` to read (parallel to a cylinder's axis, as
    /// steep as a cone) stands nowhere under its tangent at either end, by
    /// `slope`, the distance's rate along the line. The stretch is as its
    /// ends are where one of the two tangents falls no farther than the
    /// zero under the surface (`curve_face_end_run`).
    fn read(
        &self,
        slope: impl Fn(T) -> T,
        lowest: impl FnOnce() -> Option<T>,
        open: Option<geom_core::Indeterminate>,
        band: Band,
    ) -> Pieces {
        let Run { root, end } = self.run;
        let not_under = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Zero | Sign::Positive));
        if !self.free.is_bounded() {
            let tangent = |at: T, dist: T, to: T| {
                run_piece(dist + (slope(at) * (to - at)).min(T::zero()), band)
            };
            let from_end = tangent(end, self.end_dist, root);
            if not_under(&from_end) || not_under(&tangent(root, self.root_dist, end)) {
                return as_the_ends(open);
            }
            return Pieces::Neither(open.or(from_end.err()));
        }
        let diag = match run_point(self.least, band) {
            Ok(Sign::Zero) => return as_the_ends(open),
            Ok(Sign::Positive | Sign::Negative) => return Pieces::Off,
            Err(diag) => diag,
        };
        let side = |t: T| {
            decide(
                "curve_face_end_run_nearest",
                Margin::of(t - self.free),
                band,
            )
        };
        let monotone = matches!(
            (side(root), side(end)),
            (Ok(Sign::Positive), Ok(Sign::Positive)) | (Ok(Sign::Negative), Ok(Sign::Negative))
        );
        if monotone || lowest().is_some_and(|least| not_under(&run_point(least, band))) {
            as_the_ends(open)
        } else {
            Pieces::Neither(open.or(Some(diag)))
        }
    }
}

/// **A line against a cone's axis from its apex**: a point's distance from
/// the axis along it is `√(m² + s²(t − t₀)²)`, and its height over the
/// apex `h₀ + σt`.
struct ConeLine<T> {
    /// `s`, the line's rate across the axis.
    across: T,
    /// `σ`, its rate along it.
    along: T,
    /// `t₀`, where it is nearest the axis.
    nearest: T,
    /// `m`, its distance from the axis there.
    off_axis: T,
    /// `h₀`.
    height: T,
    sin: T,
    cos: T,
}

impl<T: Real> ConeLine<T> {
    fn new(line: geom::Line<T>, axis: geom::Line<T>, half_angle: T) -> Self {
        let (sin, cos) = half_angle.sin_cos();
        let (d, n) = (line.dir.get(), axis.dir.get());
        let w = line.origin - axis.origin;
        let turned = d.cross(n);
        let across = turned.norm();
        Self {
            across,
            along: d.dot(n),
            nearest: T::zero() - w.cross(n).dot(turned) / turned.norm_squared(),
            off_axis: w.cross(d).dot(n).abs() / across,
            height: w.dot(n),
            sin,
            cos,
        }
    }

    fn height_at(&self, t: T) -> T {
        self.height + self.along * t
    }

    /// The elevation's rate at `t` from a nappe whose height the line
    /// climbs at `climb`.
    fn slope(&self, climb: T, t: T) -> T {
        let from = t - self.nearest;
        let rho = (self.off_axis.powi(2) + (self.across * from).powi(2)).sqrt();
        self.cos * self.across.powi(2) * from / rho - self.sin * climb
    }

    /// `√((s·cos α)² − (σ·sin α)²)`: a number where the line crosses the
    /// axis faster than a ruling climbing as it does, so where its
    /// elevation has a least point.
    fn turn(&self) -> T {
        ((self.across * self.cos).powi(2) - (self.along * self.sin).powi(2)).sqrt()
    }
}

/// **A line's run on a cone** ([`line_run`]), `dist` its elevation from the
/// nearer nappe, which is the double cone's distance.
///
/// From one nappe the elevation is convex along the line. So a run whose
/// ends are decided on one side of the plane through the apex square to
/// the axis (`curve_face_end_run_apex`) is one [`Stretch`]. Any other is
/// split where the line crosses that plane, each side read from its own
/// nappe and the crossing itself read (`curve_face_end_run_at`): a run
/// through the apex is on where it is on throughout, whichever nappes it
/// stands on. A run with neither end decided to a side stands within the
/// band's gap of the apex's plane, and is on where its length and its
/// end's distance together are within the zero (`curve_face_end_run`).
fn cone_run<T: Decide>(
    cone: &ConeLine<T>,
    dist: &dyn Fn(T) -> Option<T>,
    (run, root_dist): (Run<T>, T),
    open: Option<geom_core::Indeterminate>,
    band: Band,
) -> Option<Pieces> {
    let end_dist = dist(run.end)?;
    let nappe = |t: T| {
        let height = Margin::of(cone.height_at(t));
        match decide("curve_face_end_run_apex", height, band) {
            Ok(Sign::Positive) => Some(crate::Nappe::Opening),
            Ok(Sign::Negative) => Some(crate::Nappe::Mirror),
            Ok(Sign::Zero) | Err(_) => None,
        }
    };
    let turn = cone.turn();
    // The run `(root, end)`, its ends at those distances, on `nappe`.
    let stretch = |run: Run<T>, (root_dist, end_dist): (T, T), nappe: crate::Nappe, open| {
        let climb = nappe.turn(cone.along);
        let past = climb * cone.sin * cone.off_axis / (cone.across * turn);
        let free = cone.nearest + past;
        let (lo, hi) = run.ascending();
        let stretch = Stretch {
            run,
            root_dist,
            end_dist,
            free,
            least: dist(free.max(lo).min(hi))?,
        };
        let lowest = || {
            dist(free).map(|read| {
                T::meet_readings(read, || {
                    cone.off_axis * turn / cone.across
                        - nappe.turn(cone.height_at(cone.nearest)) * cone.sin
                })
            })
        };
        Some(stretch.read(|t| cone.slope(climb, t), lowest, open, band))
    };
    let (of_root, of_end) = match (nappe(run.root), nappe(run.end)) {
        (Some(root), Some(end)) if root == end => {
            return stretch(run, (root_dist, end_dist), root, open);
        }
        (Some(root), _) => (root, root.other()),
        (None, Some(end)) => (end.other(), end),
        (None, None) => {
            let bound = end_dist.abs() + (run.end - run.root).abs();
            return Some(match run_piece(bound, band) {
                Ok(Sign::Zero) => as_the_ends(open),
                Ok(_) => Pieces::Neither(open),
                Err(diag) => Pieces::Neither(open.or(Some(diag))),
            });
        }
    };
    let (lo, hi) = run.ascending();
    let at = (T::zero() - cone.height / cone.along).max(lo).min(hi);
    let at_dist = dist(at)?;
    let open = match run_point(at_dist, band) {
        Ok(Sign::Zero) => open,
        Ok(Sign::Positive | Sign::Negative) => return Some(Pieces::Off),
        Err(diag) => open.or(Some(diag)),
    };
    let to = Run {
        root: run.root,
        end: at,
    };
    let from = Run {
        root: at,
        end: run.end,
    };
    let sides = [
        stretch(to, (root_dist, at_dist), of_root, open)?,
        stretch(from, (at_dist, end_dist), of_end, open)?,
    ];
    Some(match sides {
        [Pieces::Off, _] | [_, Pieces::Off] => Pieces::Off,
        [Pieces::On, Pieces::On] => Pieces::On,
        [Pieces::Neither(diag), Pieces::On] | [_, Pieces::Neither(diag)] => Pieces::Neither(diag),
    })
}

/// A run whose ends say the whole of it: on, or in the gap where `open` is
/// an end's reading there.
fn as_the_ends(open: Option<geom_core::Indeterminate>) -> Pieces {
    open.map_or(Pieces::On, |diag| Pieces::Neither(Some(diag)))
}

/// **The carrier's point at `t` read by its distance from the surface**:
/// on within the band's zero, off past it, uncertified in its gap, and
/// [`RunReading::Unread`] on a surface with no distance here (a spline,
/// and a cone but for a line's).
pub(super) fn end_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t: T,
    band: Band,
) -> RunReading {
    if distance(surface, carrier.eval(t)).is_none() && !reads_as_a_line(surface, carrier) {
        return RunReading::Unread;
    }
    height(surface, carrier.eval(t)).map_or(RunReading::Unread, |(dist, _)| end_at(dist, band))
}

/// [`end_reading`] of a point at distance `dist` from the surface.
fn end_at<T: Decide>(dist: T, band: Band) -> RunReading {
    match decide("curve_face_end_run_at", Margin::of(dist), band) {
        Ok(Sign::Zero) => RunReading::On,
        Ok(Sign::Positive | Sign::Negative) => RunReading::Off,
        Err(diag) => RunReading::Uncertified(Some(diag)),
    }
}

/// [`run_on`] the plane through `origin` with unit normal `normal`. A
/// line's distance from it is affine, so its two ends say the run.
pub fn run_on_plane<T: Decide>(
    (origin, normal): (Point3<T>, Vec3<T>),
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    let dist = |q: Point3<T>| Some(((q - origin).dot(normal), normal));
    if carrier.as_line().is_some() {
        let ends = [run.end, run.root];
        return ends_then(dist, carrier, &ends, as_the_ends, band) == RunReading::On;
    }
    run_within(dist, MedialDistance::Unbounded, carrier, run, band)
}

/// A circle's centre, read through its readings: its point at `0`, back
/// along its seam by its radius.
fn circle_centre<T: Real>(circle: &geom::Circle<T>) -> Point3<T> {
    use geom::Conic;
    circle.point_at(T::zero()) - circle.u_ref() * circle.radius()
}

/// K name: the frame a wall surface is minted on: a plane's
/// ([`geom_core::RigidMotion::from_axis_and_reference`] in
/// `plane_through`) and a cylinder's
/// ([`geom_core::RigidMotion::from_aim_and_reference`] in
/// `cylinder_over`).
const WALL_FRAME: &str = "curve_face_wall_frame";

/// The cylinder over a circle: its own frame's axis and seam, its radius.
/// `None` where the frame or the radius is not decided.
fn cylinder_over<T: Decide>(circle: &geom::Circle<T>, band: Band) -> Option<geom::Surface<T>> {
    let motion = geom_core::RigidMotion::from_aim_and_reference(
        circle_centre(circle),
        circle.axis_unit(),
        circle.u_ref(),
        WALL_FRAME,
        band,
    )
    .ok()?;
    let radius =
        geom::Radius::of_size(circle.radius_size(), geom::RadiusMint::Convention, band).ok()?;
    Some(geom::Surface::Cylinder {
        frame: geom::Frame::of_motion(&motion),
        radius,
    })
}

/// The plane through `origin` with normal along `normal`, `reference` its
/// seam. `None` where the frame is not decided.
fn plane_through<T: Decide>(
    origin: Point3<T>,
    normal: Vec3<T>,
    reference: Vec3<T>,
    band: Band,
) -> Option<geom::Surface<T>> {
    let motion = geom_core::RigidMotion::from_axis_and_reference(
        origin, normal, reference, WALL_FRAME, band,
    )
    .ok()?;
    Some(geom::Surface::Plane {
        frame: geom::Frame::of_motion(&motion),
    })
}

/// **A curve's wall against a face whose normal at the vertex `at` is
/// `n`**: a surface through the curve, square to the face there as far
/// as the curve allows, which a curve leaving the vertex in the face
/// crosses where it crosses the curve.
///
/// - A line's is the plane through it holding `n`: its positive side is
///   `n̂ × t` (`t` the line's direction).
/// - A circle has two: its own plane (positive along its axis), and the
///   cylinder over it (positive outward). Each one's normal at the vertex
///   is square to the circle's tangent, so `n` lies between them; the
///   wall is the squarer to the face, the one whose normal reads the
///   smaller cosine against `n` (`curve_face_wall_kind`, the difference
///   of the two cosines levered at the circle's radius). So a circle in
///   a plane face has the cylinder and a rim on a cylinder its own
///   plane; a circle of latitude `λ` on a sphere has its own plane below
///   `45°` and the cylinder above it; a rim on a cone has its own plane
///   where the cone is steep (its half-angle under `45°`) and the
///   cylinder where it is flat. Where the two read alike within the band,
///   both are as square, and the wall is its own plane.
///
/// `None` for any other curve, and where the wall's frame or radius is
/// not decided.
pub fn wall<T: Decide>(
    curve: &geom::Curve3<T>,
    n: Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<geom::Surface<T>> {
    let n = n.normalize();
    if let Some(line) = curve.as_line() {
        let dir = line.dir.get();
        return plane_through(line.origin, n.cross(dir), dir, band);
    }
    let circle = curve.as_circle()?;
    let centre = circle_centre(circle);
    let axis = circle.axis_unit().get();
    let radial = (at - centre).normalize();
    let arm = crate::curvature_arm::circle_curvature_arm(circle);
    let tilt = axis.dot(n).abs() - radial.dot(n).abs();
    match decide("curve_face_wall_kind", Margin::levered(tilt, arm), band) {
        Ok(Sign::Positive) => cylinder_over(circle, band),
        _ => plane_through(centre, axis, circle.u_ref(), band),
    }
}

/// **The side of a curve `bound`'s wall against the face with normal `n`
/// a span leaves its end `from` to** ([`wall`]): [`departure`] against
/// the wall. `Above` is the wall's positive side.
///
/// **The premise, enforced**: the side is the one the span leaves the
/// vertex to, read up to its first meeting with the wall past the
/// vertex, not with the bound. A wall can meet the face again away from
/// the bound (a ruling's plane holds the cylinder's axis and meets it
/// again at the opposite ruling; a torus parallel's plane meets the torus
/// again at the parallel across its crest), and a span reaching that far
/// would read the side past the second meeting. [`departure`] reads the
/// span's crossings with the wall itself, so its stretch ends at the
/// first. A crossing joined to the vertex by a run decided on the wall is
/// the vertex's (the end rule), and the stretch starts past the run.
///
/// # Errors
///
/// [`DepartureRefusal::Unread`] where `bound` has no wall; otherwise
/// [`departure`]'s.
pub fn departure_from_curve<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    bound: &geom::Curve3<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal> {
    let (t0, t1) = span.params();
    let at = span.carrier().eval(match from {
        crate::curve_pair::SpanEnd::Start => t0,
        crate::curve_pair::SpanEnd::Stop => t1,
    });
    let surface = wall(bound, n, at, band).ok_or(DepartureRefusal::Unread)?;
    departure(span, from, &surface, band)
}

/// **Whether every point of `carrier` over `run` is decided on the curve
/// `other`** (a line or a circle):
/// the end rule's run for two curves (`curve_pair::meet`).
///
/// A point's distance from a curve has no bounded second derivative at
/// the curve, so it is read as two distances that have one: from a plane
/// `P` holding `other` and the run, and, within `P`, from `other`'s
/// extrusion square to `P` (a plane through a line, the cylinder over a
/// circle, whose reach is its radius). A point within `ζ/√2` of each lies
/// within `ζ` of the curve, so each is certified ([`run_within`]) on the
/// band narrowed by `√2`. `P` is a circle's own plane; for a line, the
/// plane through it and a line run's direction, or a conic run's plane.
/// `false` on any other curve, and where the band cannot be narrowed.
pub fn run_on_curve<T: Decide>(
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    other: &geom::Curve3<T>,
    band: Band,
) -> bool {
    let root_half = core::f64::consts::FRAC_1_SQRT_2;
    let Ok(narrow) = Band::new(band.zero() * root_half, band.escalate() * root_half) else {
        return false;
    };
    let on_plane =
        |origin: Point3<T>, normal: Vec3<T>| run_on_plane((origin, normal), carrier, run, narrow);
    if let Some(circle) = other.as_circle() {
        let (centre, n) = (circle_centre(circle), circle.axis_unit().get());
        return on_plane(centre, n)
            && cylinder_over(circle, band).is_some_and(|wall| run_on(&wall, carrier, run, narrow));
    }
    let Some(line) = other.as_line() else {
        return false;
    };
    let d = line.dir.get();
    // `P`'s normal, square to the line: across the two lines, or a conic
    // run's own plane normal with its part along the line taken off.
    let n = match (carrier.as_line(), carrier.conic()) {
        (Some(own), _) => d.cross(own.dir.get()),
        (None, Some(conic)) => {
            let axis = conic.axis_unit().get();
            axis - d * axis.dot(d)
        }
        (None, None) => return false,
    };
    // A line run parallel to the line names no plane: not certified.
    if !matches!(
        decide("curve_face_end_run_plane", Margin::of(n.norm()), band),
        Ok(Sign::Positive)
    ) {
        return false;
    }
    let n = n.normalize();
    on_plane(line.origin, n) && on_plane(line.origin, d.cross(n).normalize())
}

/// **Whether every point of `carrier` over `run` is decided within the
/// band's zero of a surface**,
/// `dist` a point's signed distance from it with the unit normal at its
/// foot and `rho` its reach. The run is bisected. A piece reaches at most
/// `ℓ` metres along the curve from its middle `m`
/// ([`geom_core::bisect::reach`] at the carrier's greatest speed over the
/// run), and every point of it is on the surface where the greater end
/// of `|dist|`'s range over it ([`piece_range`], its second-order bound
/// taken where the piece is decided clear of the surface's medial axis,
/// `curve_face_end_run_off_axis`) decides zero (`curve_face_end_run`).
///
/// The speed is [`geom::carrier_speed::speed_between`]'s over the run. On
/// a rational spline that bound is certified at `Interval`; at `f64` it
/// is the same expression in round-to-nearest, not a bound at extreme
/// weights, and the run's certificate is as good as it.
///
/// The pieces are read by [`walk_pieces`]. So `true` is a certificate
/// and `false` is not one: a run that is on the surface throughout may
/// still read `false`, where its greatest distance stands near the band's
/// zero ([`run_within_reading`] tells the two apart). Its record is
/// spliced where it certifies and superseded where it does not, since no
/// answer then rests on it: the reader's next reading is its own.
pub fn run_within<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    run_within_reading(dist, rho, carrier, run, band) == RunReading::On
}

/// **[`run_within`], three ways** ([`RunReading`]). The run's two ends
/// are read first, the end asked about before the root
/// ([`geom_core::k_stats::read_in_turn`], `curve_face_end_run_off`):
/// - an end decided off the surface makes the run [`RunReading::Off`],
///   whatever the other reads, and nothing the other read is recorded.
///   The order moves no answer, only the cost: either end off makes the
///   run off, and where neither is, both were read. The end is asked
///   first because it answers far oftener, and because over a box the
///   root is the dear one to read: its carrier's point, evaluated at the
///   root's enclosure, against the surface it was solved on. The ends are
///   the two parameters as they are held, never their least and greatest,
///   which over a box are neither end where one enclosure holds the
///   other;
/// - with both ends decided within the zero, the run is read three ways
///   on its pieces, as below: an uncertified run is
///   [`RunReading::Uncertified`], and the end rule refuses on it;
/// - with an end in the band's gap, the run is read on its pieces too,
///   and an uncertified run there reads as not joined
///   ([`RunReading::Off`]), its escalation left on the record, so a leaf
///   that read it does not certify: what such an end is owed is the open
///   half of the issue named at that arm, which this reading leaves open.
///
/// The pieces are read by [`walk_pieces`]: its on is
/// [`RunReading::On`], its off [`RunReading::Off`], and its neither
/// [`RunReading::Uncertified`] with the same diagnosis.
pub fn run_within_reading<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    let ends = [run.end, run.root];
    let pieces = |_| walk_pieces(&dist, rho, carrier, run.ascending(), band);
    ends_then(&dist, carrier, &ends, pieces, band)
}

/// **A run read at `ends`, then by `pieces` for what lies between them**
/// ([`run_within_reading`]), handed the reading of an end in the band's
/// gap where there is one.
fn ends_then<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    carrier: &geom::Curve3<T>,
    ends: &[T],
    pieces: impl FnOnce(Option<geom_core::Indeterminate>) -> Pieces,
    band: Band,
) -> RunReading {
    // The run's ends, one question: is either decided off the surface.
    // An end in the band's gap decides nothing either way: the run is read
    // on its pieces, and an uncertified run there reads as not joined
    // (below). What an end in the gap is owed is the open half of
    // `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`,
    // and this reading leaves it open.
    let ended = |ending| Err(Ended { ending, report: () });
    let off = k_stats::read_in_turn(END_RUN_OFF, ends.iter().copied(), |t| {
        let read = dist(carrier.eval(t)).map(|(dist, _)| end_at(dist, band));
        Ok::<_, core::convert::Infallible>(match read {
            Some(RunReading::Off) => Ok(Sign::Positive),
            Some(RunReading::Uncertified(Some(diag))) => ended(AttemptEnd::Undecided(diag)),
            Some(RunReading::On | RunReading::Unread | RunReading::Uncertified(None)) | None => {
                ended(AttemptEnd::Unread)
            }
        })
    });
    let gap_end = match off {
        Ok(Ok(_)) => return RunReading::Off,
        // reader_door: an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out — an end in the gap leaves its escalation on the node, and the run is read on its pieces
        Ok(Err(Unanswered::Escalated { escalation, .. })) => Some(escalation),
        Ok(Err(_)) => None,
        Err(never) => match never {},
    };
    let walk = || match pieces(gap_end) {
        Pieces::On => RunReading::On,
        Pieces::Off => RunReading::Off,
        Pieces::Neither(diag) => RunReading::Uncertified(diag),
    };
    recorded_run(
        || match walk() {
            // An end in the gap: an uncertified run reads as not joined.
            RunReading::Uncertified(_) if gap_end.is_some() => RunReading::Off,
            other => other,
        },
        |reading| *reading == RunReading::On,
    )
}

/// **What the pieces of a run read** ([`walk_pieces`]), as the walk found
/// them within [`RUN_BUDGET`] pieces.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pieces {
    /// Every piece certified within the band's zero.
    On,
    /// A point the walk read decided past the band's zero.
    Off,
    /// No point found off, and the run not certified: the first gap
    /// reading on the widest level that has one, or none where a point
    /// had no distance or the budget was spent before a gap was read.
    Neither(Option<geom_core::Indeterminate>),
}

/// **The one walk of a run's pieces** ([`Pieces`]), for the end rule
/// ([`run_within_reading`]) and for [`between`]: `run` ascending, `dist`
/// a point's signed distance from the surface with the unit normal at its
/// foot, `rho` a lower bound on the surface's reach over the run.
///
/// The pieces are read widest first, a level at a time, on one budget of
/// [`RUN_BUDGET`] pieces. A level is read whole or not at all, so a run's
/// reading is alike from either end. A piece reaches at most `ℓ` metres
/// along the curve from its middle ([`geom_core::bisect::reach`] at the
/// carrier's greatest speed over the run), and the greater end of its
/// distance's range ([`piece_range`]) bounds it. Each piece's middle is
/// read (`curve_face_end_run_at`):
/// - a middle decided off makes the run off;
/// - a middle within the zero settles its piece where the bound is within
///   the zero (`curve_face_end_run`);
/// - a middle in the gap settles its piece as in the gap where the bound
///   is within the escalation width: no point of it can be decided off;
/// - a middle with no distance is noted;
/// - any other piece is halved for the next level.
///
/// A run whose pieces all settle, none in the gap, is on. Otherwise it is
/// neither: with no diagnosis where a middle had no distance; else with
/// the first gap reading on the widest level that has one, which may
/// depend on the carrier's direction; else, the budget spent, with none.
fn walk_pieces<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Pieces {
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let bend = geom::carrier_speed::curvature_hi_over(carrier, run);
    // The bound scaled so the band's escalation stands at its zero: a
    // scaled bound within the zero is one within the escalation.
    let to_zero = band.zero_width().at::<T>() / band.escalate_width().at::<T>();
    let mut budget = Budget::new(RUN_BUDGET);
    let mut level = vec![run];
    let mut widest_gap = None;
    let mut unread = false;
    let neither = |gap: Option<_>, unread: bool| Pieces::Neither(gap.filter(|_| !unread));
    loop {
        if level.is_empty() {
            return match widest_gap {
                None if !unread => Pieces::On,
                gap => neither(gap, unread),
            };
        }
        if budget.left() < level.len() {
            return neither(widest_gap, unread);
        }
        let mut next = Vec::with_capacity(2 * level.len());
        let mut level_gap = None;
        let walk = bisect_within(level, &mut budget, |(a, b): (T, T)| {
            let mid = geom::mid_param(a, b);
            let Some((at, normal)) = dist(carrier.eval(mid)) else {
                unread = true;
                next.extend([(a, mid), (mid, b)]);
                return Step::Settled;
            };
            let gap = match run_point(at, band) {
                Ok(Sign::Positive | Sign::Negative) => return Step::Stop(Pieces::Off),
                Err(diag) => Some(diag),
                Ok(Sign::Zero) => None,
            };
            level_gap = level_gap.or(gap);
            let ell = geom_core::bisect::reach(speed, (a, b));
            let bound = run_piece_bound(rho, bend, (at, normal), carrier.deriv(mid), ell, band);
            let settles = match gap {
                None => run_piece_within(bound, band),
                Some(_) => run_piece_within(bound * to_zero, band),
            };
            if !settles {
                next.extend([(a, mid), (mid, b)]);
            }
            Step::Settled
        });
        // No visit halves, so a level read only where the budget holds it
        // never runs the budget out.
        match walk {
            Ok(Some(stop)) => return stop,
            Ok(None) => {}
            Err(geom_core::bisect::Exhausted) => {
                unreachable!("a level is read only where the budget holds it whole")
            }
        }
        widest_gap = widest_gap.or(level_gap);
        level = next;
    }
}

/// A run's bisection, `walk`, its decisions on the node and its escalations
/// with them only where what it read rests on them (`rests`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a run's bisection within the band: spliced where its reading rests on its escalations, superseded where another reading answers instead"
)]
fn recorded_run<R>(walk: impl FnOnce() -> R, rests: impl FnOnce(&R) -> bool) -> R {
    let (read, record) = k_stats::detached(walk);
    if rests(&read) {
        k_stats::splice(record);
    } else {
        k_stats::splice_superseded(record);
    }
    read
}

/// The upper end of a piece's [`piece_range`], with [`piece_curl`] asked
/// whether the piece is clear of the medial axis: `at` its middle's distance
/// and normal, `velocity` the carrier's there, `ell` its half length.
fn run_piece_bound<T: Decide>(
    rho: MedialDistance<T>,
    bend: T,
    (dist, normal): (T, Vec3<T>),
    velocity: Vec3<T>,
    ell: T,
    band: Band,
) -> T {
    let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
        matches!(
            decide("curve_face_end_run_off_axis", Margin::of(axis_gap), band),
            Ok(Sign::Positive)
        )
    });
    piece_range(dist, slope_along(normal, velocity), ell, curl).1
}

/// Whether a piece whose distance from the surface is at most `bound` is
/// within the band's zero throughout.
fn run_piece_within<T: Decide>(bound: T, band: Band) -> bool {
    matches!(run_piece(bound, band), Ok(Sign::Zero))
}

/// The greatest distance a stretch of a run may stand at, decided.
fn run_piece<T: Decide>(bound: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    decide("curve_face_end_run", Margin::of(bound), band)
}

/// A point of a run's distance from the surface, decided.
fn run_point<T: Decide>(dist: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    decide("curve_face_end_run_at", Margin::of(dist), band)
}

/// **Whether a span stays on a surface between two of its points**
/// ([`between`]).
#[derive(Clone, Copy, Debug)]
pub enum Between {
    /// Every point of the run is decided within the band's zero of the
    /// surface.
    Stays,
    /// A point of the run is decided off the surface.
    Leaves,
    /// Neither: a point of the run read in the band's gap (with its
    /// diagnosis) and none found off, or the run not read out within
    /// [`RUN_BUDGET`] pieces, or a surface with no distance here (a
    /// spindle's sheet, a spline).
    Undecided(Option<geom_core::Indeterminate>),
}

/// **[`Between`] for the run of `carrier` between two parameters**, the
/// first where the reader holds the carrier on the surface ([`Run`]'s
/// root). A line's run on a plane, a cylinder, a sphere or a cone is read at the
/// other and between them ([`line_run`]). Any other is read by
/// the one walk of a run's pieces ([`walk_pieces`]), on a cone with a
/// reach of its own ([`cone_reach`]): its on is `Stays`, its off
/// `Leaves`, its neither `Undecided`. So `Stays` is a certificate, and
/// `Leaves` rests on a point read, never on what a probe steps over. An
/// end rule's reading ([`run_reading`]) reads the same pieces and adds
/// the run's ends, and reads a run with an end in the gap as not joined,
/// which does not say the span left.
///
/// The walk's decisions stand on the node; its escalations do so only where
/// the answer is `Undecided`.
pub(super) fn between<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Between {
    let (root, end) = run;
    let run = super::ascending(run);
    let Some(rho) = reach(surface).or_else(|| cone_reach(surface, carrier, run, band)) else {
        return Between::Undecided(None);
    };
    let walked = || walk_pieces(|q| height(surface, q), rho, carrier, run, band);
    let line = |open| line_run(surface, carrier, (Run { root, end }, &[end]), open, band);
    let pieces = || {
        if !reads_as_a_line(surface, carrier) {
            return walked();
        }
        match end_reading(surface, carrier, end, band) {
            RunReading::Off => Pieces::Off,
            RunReading::Uncertified(open) => line(open).unwrap_or_else(walked),
            RunReading::On | RunReading::Unread => line(None).unwrap_or_else(walked),
        }
    };
    let walk = || match pieces() {
        Pieces::On => Between::Stays,
        Pieces::Off => Between::Leaves,
        Pieces::Neither(diag) => Between::Undecided(diag),
    };
    recorded_run(walk, |read| matches!(read, Between::Undecided(_)))
}

/// **A point's signed distance from the surface and the unit normal
/// there**: [`distance`]'s, and a cone's, whose implicit residual is its
/// elevation, the distance itself ([`crate::cone_elevation`]). `None` on a
/// spindle's sheet and a spline.
pub(super) fn height<T: Real>(surface: &geom::Surface<T>, q: Point3<T>) -> Option<(T, Vec3<T>)> {
    match distance(surface, q) {
        Some((dist, _, normal)) => Some((dist, normal)),
        None => (surface.kind() == geom::SurfaceKind::Cone).then(|| {
            (
                crate::implicit_residual(surface, q),
                crate::implicit_gradient(surface, q),
            )
        }),
    }
}

/// **A length no greater than a cone's reach over a run of `carrier`**. At
/// slant `L` from the apex the medial axis stands `L·tan α` in along the
/// normal (the cone's axis) and `L·cot α` out (the plane through the apex
/// square to it), and `L·sin α·cos α` is no more than either: a point's
/// distance from the axis times its height over that plane, over its
/// distance from the apex. That is a length whose rate is at most one per
/// metre moved, so it is read at the run's middle, less the run's half
/// length, and less the band's escalation for a point's foot, which stands
/// no farther off where a piece is read. Where the run may reach the apex
/// this is no positive length, and no piece reads clear of the medial axis.
fn cone_reach<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Option<MedialDistance<T>> {
    let frame = surface
        .frame()
        .filter(|_| surface.kind() == geom::SurfaceKind::Cone)?;
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let from_apex = carrier.eval(geom::mid_param(run.0, run.1)) - frame.origin();
    let (off_axis, up) = (
        from_apex.cross(frame.axis()).norm(),
        from_apex.dot(frame.axis()).abs(),
    );
    Some(MedialDistance::Bounded(
        off_axis * up / from_apex.norm()
            - geom_core::bisect::reach(speed, run)
            - band.escalate_width().at::<T>(),
    ))
}

/// **Which side of a surface a span leaves one of its ends to**
/// ([`departure`]), by the surface's [`distance`]: along its normal, or
/// against it, or on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// Along the normal at the foot: `distance` positive.
    Above,
    /// Against it.
    Below,
    /// Within the band of the surface from the end to the next meeting.
    On,
}

/// Why [`departure`] read no side.
#[derive(Clone, Copy, Debug)]
pub enum DepartureRefusal {
    /// The surface has no [`distance`] here (a cone, a spline).
    Unread,
    /// The crossing reading refused: its leading window's why
    /// ([`super::CrossRefusal::leading`]).
    Cross(super::CrossWhy),
    /// The stretch's middle reads in the band (with its diagnosis), or
    /// within its zero where the stretch is not certified on the surface
    /// (`None`).
    InBand(Option<geom_core::Indeterminate>),
}

/// **The side of `surface` a span leaves its end `from` to, past that
/// end's meeting**: the one reading of where an edge goes past a vertex
/// it shares with a face.
///
/// The span is read against the surface by the crossing reading
/// ([`super::cross()`]), end rule included. The end's meeting is its
/// chord's or its run's ([`super::OnSpan::Joined`], or the run a ring
/// composite's end stands for); the stretch read is
/// the span's from the far end of that run (or the end itself) to the
/// next meeting along the span (or the other end). No meeting lies inside
/// it, so the side is that of any point of it decided off the surface
/// by its [`distance`] (`curve_face_departure`): its far end where that
/// is the span's end and no meeting, else its middle. A span the pose
/// reads lying on the surface leaves [`Leaves::On`], and so does a
/// stretch read within the band's zero where the run reading certifies
/// the whole of it on the surface.
///
/// # Errors
///
/// [`DepartureRefusal`].
pub fn departure<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal> {
    use super::OnSpan;
    use crate::curve_pair::SpanEnd;
    if reach(surface).is_none() {
        return Err(DepartureRefusal::Unread);
    }
    // A refusal's meetings are exact outside its windows: the stretch is
    // read up to the nearest window, and refused only where the end's own
    // meeting is not among them.
    let (meetings, windows, refused) = match super::cross(span, surface, band) {
        Ok(crossings) if matches!(crossings.pose, super::Pose::Lies(_)) => return Ok(Leaves::On),
        Ok(crossings) => (crossings.meetings, Vec::new(), None),
        Err(refused) => {
            let why = refused.leading().why;
            (refused.found, refused.windows, Some(why))
        }
    };
    let (t0, t1) = span.params();
    let (t0, t1) = (t0.without_tangent(), t1.without_tangent());
    let forward = from == SpanEnd::Start;
    // Each meeting as the stretch of parameters it holds, ordered from
    // `from`: its near and far parameter as the span is walked from there.
    let mut held: Vec<(T::Value, T::Value, bool)> = meetings
        .iter()
        .map(|m| {
            let (lo, hi) = match m.on_span {
                OnSpan::Joined { run, .. } => run,
                OnSpan::End(at) => m.place.end_run().unwrap_or(match at {
                    SpanEnd::Start => (t0, t0),
                    SpanEnd::Stop => (t1, t1),
                }),
                OnSpan::Inside => (m.place.value(), m.place.value()),
            };
            let own = m.on_span.end() == Some(from);
            if forward {
                (lo, hi, own)
            } else {
                (hi, lo, own)
            }
        })
        .collect();
    if !forward {
        held.reverse();
    }
    let (end, other) = if forward { (t0, t1) } else { (t1, t0) };
    // The stretch: past the end's own meeting, to the next one.
    let start = held
        .iter()
        .filter(|(_, _, own)| *own)
        .map(|&(_, far, _)| far)
        .last()
        .unwrap_or(end);
    // A touch or tangency window whose near end is within the band of the
    // end's point holds the end's meetings, and the stretch starts past
    // it: a touch or a pair of roots the method could not tell apart
    // there, or the ring composite's run from an end it could not place.
    // The side past them is the same whichever the window holds.
    let mut windows = windows;
    let mut start = start;
    if let Some(why) = refused
        && !held.iter().any(|&(_, _, own)| own)
    {
        let touch = matches!(
            why,
            super::CrossWhy::Method {
                fault: MeetFault::Touch(_)
                    | MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                ..
            }
        );
        let (carrier, end_point) = (
            span.carrier().value_view(),
            span.carrier().value_view().eval(end),
        );
        let at_end = windows.iter().position(|w| {
            let near = if forward { w.window.0 } else { w.window.1 }.without_tangent();
            matches!(
                decide(
                    "curve_face_departure",
                    Margin::of((carrier.eval(near) - end_point).norm()),
                    band
                ),
                Ok(Sign::Zero)
            )
        });
        match at_end {
            Some(k) if touch => {
                let w = windows.remove(k).window;
                start = if forward { w.1 } else { w.0 }.without_tangent();
            }
            _ => return Err(DepartureRefusal::Cross(why)),
        }
    }
    // Whether a meeting, or a window past it, holds the stretch's start.
    let met = held.iter().any(|&(_, _, own)| own) || refused.is_some();
    let next = held
        .iter()
        .filter(|(_, _, own)| !*own)
        .map(|&(near, _, _)| near)
        .next();
    let ends_free = next.is_none() && windows.is_empty();
    let nearer = |a: T::Value, b: T::Value| if forward { a.min(b) } else { a.max(b) };
    let stop = windows
        .iter()
        .map(|w| {
            let (lo, hi) = (w.window.0.without_tangent(), w.window.1.without_tangent());
            if forward { lo } else { hi }
        })
        .fold(next.unwrap_or(other), nearer);
    let (carrier, on) = (span.carrier().value_view(), surface.value_view());
    // No meeting lies inside the stretch, so a point of it decided off the
    // surface gives its side: its far end where that is the span's other
    // end and no meeting, the farthest from the surface it reaches there,
    // then its middle.
    let mid = geom::mid_param(start, stop);
    let mut samples = Vec::with_capacity(2);
    if ends_free {
        samples.push(stop);
    }
    samples.push(mid);
    let mut in_band = None;
    for t in samples {
        let Some((dist, _, _)) = distance(&on, carrier.eval(t)) else {
            return Err(DepartureRefusal::Unread);
        };
        match decide("curve_face_departure", Margin::of(dist), band) {
            Ok(Sign::Positive) => return Ok(Leaves::Above),
            Ok(Sign::Negative) => return Ok(Leaves::Below),
            Ok(Sign::Zero) => {}
            Err(diag) => in_band = in_band.or(Some(diag)),
        }
    }
    if in_band.is_none()
        && run_on(
            &on,
            &carrier,
            // The stretch's end a meeting holds is the root; the other is
            // the end asked about.
            if met || next.is_none() {
                Run {
                    root: start,
                    end: stop,
                }
            } else {
                Run {
                    root: stop,
                    end: start,
                }
            },
            band,
        )
    {
        return Ok(Leaves::On);
    }
    Err(DepartureRefusal::InBand(in_band))
}
