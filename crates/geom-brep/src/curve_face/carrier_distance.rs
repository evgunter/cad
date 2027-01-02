//! **A point's distance from a surface carrier, and a run of a curve
//! certified on one.**
//!
//! [`distance`] is a point's signed distance from the carrier, with its
//! foot and the unit normal there, on the carriers that have one in
//! closed form: a plane, a sphere, a cylinder and a ring torus. ρ is the
//! carrier's reach ([`reach`]), the distance from it to its medial axis:
//! a sphere's or a cylinder's radius, a ring torus's `min(r, R − r)`, and
//! no bound on a plane. A cone's shrinks to nothing at its apex, so its
//! distance is read by a reader that knows its run ([`foot`],
//! [`reach_over`]). An elliptic cylinder's distance has no closed form.
//! [`foot`] finds it near the wall, and ρ is there the depth that it is
//! found to ([`crate::elliptic_wall::found_within`]), under the distance to
//! the medial axis. Farther off it answers a length under the distance and
//! one over it, each by its own name ([`Nearest`]). Within ρ of the carrier the distance is smooth,
//! and its second derivative along any unit direction is at most
//! `1/(ρ − |dist|)`.
//!
//! [`run_reading`] ([`ends_then`]) is the curve × face lane's
//! reading of a run against the other object, on, off or neither, which
//! the end rule takes ([`crate::curve_pair::Span::place_root`]); [`run_on`]
//! is its certificate alone. A line's run on a surface it has a convex
//! distance from is read in closed form ([`ConvexLine`]), a conic's on a plane
//! at its crests ([`at_the_crests`]), and any other on its pieces
//! ([`walk_pieces`]).

use geom::cover::Meridian;
use geom_core::bisect::{Budget, Step, bisect, bisect_within};
use geom_core::k_stats::{
    self, AttemptEnd, Ended, Unanswered, Wanting, decide, one_sided, rests_on_the_last, search_step,
};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Margin, NonzeroSign, Point3, Real, Sign, SizedPass, UnitVec3, Vec3};

use crate::claim::at_least;
use crate::curve_pair::MeetFault;

geom_core::decisions! {
    /// What a wall through an edge is minted as, and what the departure
    /// from a surface reads of its own ([`departure`], whose side is its
    /// caller's reading).
    pub enum WallRead {
        /// The wall's axis has a direction to be framed on.
        ///
        /// The frame a wall surface is minted on: a plane's
        /// ([`geom_core::RigidMotion::from_axis_and_reference`] in
        /// `plane_through`) and a cylinder's
        /// ([`geom_core::RigidMotion::from_aim_and_reference`] in
        /// `cylinder_over`).
        Frame,
        /// Which of two walls stands the squarer to the face.
        Kind,
        /// A point the departure starts from is at the edge's end: the near
        /// end of a window the crossing reading refused, or a closed span's
        /// other end.
        WindowAtEnd,
    }
}

geom_core::decisions! {
    /// Whether a crossing's run reaches its edge's end, read on the
    /// face's carrier.
    pub enum EndRunRead {
        /// The run is certified within its pieces.
        ///
        /// The meter a refusal names where a root's place turns on a run
        /// read [`RunReading::Uncertified`] with no diagnosis: its budget
        /// spent with no point read in the gap, or a point with no
        /// distance. The name says the first.
        Budget,
        /// **Either end of a run is decided off the object**
        /// ([`ends_then`]): the reader door's key
        /// ([`geom_core::k_stats::read_in_turn`]), read end first and then
        /// root, each a point's reading ([`EndRunRead::At`]); `Positive`
        /// where one is off, whichever side. It asks of two points what
        /// `At` asks of one, and is named apart from it because a door's
        /// key that equalled a funnel predicate's would file two questions
        /// under one name.
        Off,
        /// **A point of the carrier read by its distance from the
        /// surface**: on within the band's zero, off past it, in its gap
        /// neither. The one predicate for a span's end ([`end_reading`]),
        /// a run's end inside [`EndRunRead::Off`]'s question, a run piece's
        /// middle, and the highest and lowest points of a conic's run on a
        /// plane.
        At,
        /// A conic goes some way along the line that its run is read
        /// against, so its axis is not the line's and the two name a plane
        /// through the line.
        Plane,
        /// The run keeps off the carrier's axis.
        OffAxis,
        /// A stretch's farthest point is on the carrier: one piece's, or a whole
        /// run's where the walk reads it at once.
        Run,
        /// **Whether a run lies on the object throughout** ([`recorded_run`]):
        /// one question on the record, Zero where every piece is decided on it, or
        /// of a conic on a plane its highest and lowest points, and
        /// `Positive` where a point is decided off, whichever side. It asks of
        /// the run what [`EndRunRead::Run`] asks of one piece, and is named
        /// apart from it as [`EndRunRead::Off`] is from [`EndRunRead::At`].
        Throughout,
        /// A line's nearest approach stands past the band.
        Nearest,
        /// Which side of the plane through a cone's apex, square to its
        /// axis, an end of the run stands, which picks how the run is
        /// read: the two ways cannot answer against each other (ledger row
        /// F70).
        Apex,
    }
}

/// A carrier's reach ρ, no greater than the distance from it to its medial
/// axis (module docs).
#[derive(Clone, Copy, Debug)]
pub enum MedialDistance<T> {
    /// The distance to the medial axis.
    Bounded(T),
    /// A plane's: it has no medial axis, and its level sets do not bend.
    Unbounded,
}

/// The carrier's reach; `None` for a kind whose reach is no one length or
/// is not written.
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
        // A point's distance from a spheroid is a quartic's root, and
        // neither it nor the reach is written yet.
        geom::Surface::Cone(_)
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Spheroid { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => crate::elliptic_wall::elliptic_section(surface)
            .map(|(_, section)| crate::elliptic_wall::found_within(section))
            .map(MedialDistance::Bounded),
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
        geom::Surface::Cylinder { frame, .. } | geom::Surface::Torus { frame, .. } => {
            let meridian = Meridian::of(surface)?;
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let (h, across) = (e.dot(n), e.cross(n));
            let (rho, out) = (across.norm(), n.cross(across));
            let along = match meridian {
                // Along `(ρ − R)·ô + h·n`, `ô` the axis offset's direction.
                Meridian::Circle { major, .. } => out.normalize() * (rho - major) + n * h,
                Meridian::Wall { .. } | Meridian::Lines { .. } => out,
            };
            read(along, meridian.signed(rho, h).0)
        }
        geom::Surface::Plane { frame, .. } => {
            let n = frame.axis_unit().get();
            read(n, (q - frame.origin()).dot(n))
        }
        geom::Surface::Cone(_)
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Spheroid { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
}

/// **A bound on the second derivative of the distance along a curve,
/// over a piece** ([`piece_range`]'s `curl`), its middle `most` from the
/// surface ([`Nearest::most`]): `1/(ρ − most − ℓ)` for
/// the surface's level sets, where `off_axis` reads that gap decided
/// positive (the piece keeps clear of the medial axis), plus the curve's
/// own curvature `bend`; on a plane, whose level sets are flat, `bend`
/// alone. `None` where the piece is not read clear of the axis, and
/// where `bend` is no finite length (a spline's crease or cusp).
pub fn piece_curl<T: Real>(
    rho: MedialDistance<T>,
    bend: T,
    most: T,
    ell: T,
    off_axis: impl FnOnce(T) -> bool,
) -> Option<T> {
    match rho {
        _ if !geom_core::is_finite_length(bend) => None,
        MedialDistance::Unbounded => Some(bend),
        MedialDistance::Bounded(rho) => {
            let axis_gap = rho - most - ell;
            off_axis(axis_gap).then(|| T::one() / axis_gap + bend)
        }
    }
}

/// The distance's derivative along a curve, in magnitude: the surface's
/// normal at the foot against the curve's tangent.
pub fn slope_along<T: Real>(normal: UnitVec3<T>, tangent: UnitVec3<T>) -> T {
    normal.get().dot(tangent.get()).abs()
}

/// **What a surface has nearest a point** ([`foot`]). Its two lengths are the
/// one distance within the surface's reach. Past the reach of an elliptic
/// cylinder ([`crate::elliptic_wall::found_within`]) they part, and neither
/// stands for the distance: each says which side of it it is on.
#[derive(Clone, Copy, Debug)]
pub struct Nearest<T: Real> {
    /// The signed distance, positive on the normal's side, or past the reach a
    /// length under it on the same side. What is off the surface by this is off
    /// it, and nothing of the surface is nearer than its size.
    pub least: T,
    /// The length from the point to `foot`: the distance's size, or past the
    /// reach a length over it. A ball of it about `foot` holds the point.
    pub most: T,
    /// The surface's point nearest, and past the reach a point of the surface.
    pub foot: Point3<T>,
    /// The unit normal at `foot`.
    pub normal: Vec3<T>,
}

impl<T: Real> Nearest<T> {
    /// A point at the signed distance `dist` along `normal` from `foot`.
    pub(super) fn at((dist, foot, normal): (T, Point3<T>, Vec3<T>)) -> Self {
        Self {
            least: dist,
            most: dist.abs(),
            foot,
            normal,
        }
    }
}

/// **The range of the distance over a piece of a curve**, the least it can be
/// and the greatest: the one home of the bound, read below by a reader
/// that clears a piece past a width and above by one that certifies a
/// piece within one. The piece reaches at most `ell` metres along the
/// curve from its middle, whose distance `at` holds and has the derivative
/// `slope` along the curve ([`slope_along`]). Two bounds, the tighter taken at
/// each end:
///
/// - `|least| − ell` and `most + ell`, since the distance is 1-Lipschitz and
///   lies between the two;
/// - with `curl` a bound on the distance's second derivative along the
///   curve over the piece ([`piece_curl`], which has one only within ρ,
///   where the two are the distance `d`), `d ∓ (ell·slope + ell²·curl/2)`.
///
/// At `Interval`, a `curl` unbounded above leaves the second bound
/// unbounded, which the tighter-of drops.
pub fn piece_range<T: Real>(at: &Nearest<T>, slope: T, ell: T, curl: Option<T>) -> (T, T) {
    let (lo, hi) = (at.least.abs() - ell, at.most + ell);
    match curl {
        Some(curl) => {
            let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.5);
            (lo.max(at.most - swing), hi.min(at.most + swing))
        }
        None => (lo, hi),
    }
}

/// **The range of a signed stand-off over a piece of a curve**: at `dist`
/// at the piece's middle, where it is the distance itself, and
/// [`piece_range`]'s bound either way of it, so the side is kept.
pub(crate) fn signed_range<T: Real>(dist: T, slope: T, ell: T, curl: Option<T>) -> (T, T) {
    let swing = curl.map_or(ell, |curl| {
        ell.min(ell * slope + ell.powi(2) * curl * T::from_f64(0.5))
    });
    (dist - swing, dist + swing)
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

/// The most pieces [`walk_pieces`] reads of a run before it answers with
/// what it found. No line's run on a plane, a cylinder, a sphere or a cone
/// reaches that walk ([`ConvexLine`]), nor a conic's on a plane
/// ([`at_the_crests`]). Any other conic's does, a spline's, and a line's on a
/// torus or an elliptic cylinder.
///
/// A cap: a run that spends it reads [`RunReading::Uncertified`], and the
/// end rule and [`departure`] refuse on it.
// work-bound: cap — the run reads `RunReading::Uncertified`, an undecided window that the boolean's face reading refuses on
const RUN_BUDGET: Cap = Cap::new(
    &Counted {
        name: "run_pieces",
        unit: "pieces of a run of a curve against a surface",
    },
    64,
);

/// The most pieces [`walk_pieces`] reads of a run against another curve's
/// plane or wall ([`run_on_curve`]).
///
/// A run that spends it joins nothing, and the two meetings at its ends
/// are then listed as two (`curve_pair::meet`).
// work-bound: construction — the two meetings at the run's ends are listed as two, and not joined
const JOIN_BUDGET: usize = 64;

/// **What a run or an end read neither on nor off refuses on**
/// ([`RunReading::Uncertified`]): `Ok` the band's diagnosis where a point
/// of it fell in the gap, `Err` the meter [`EndRunRead::Budget`] where a
/// run's certificate ran out (an end's own reading has always a
/// diagnosis, [`RunReading::EndInGap`]).
/// Every reader that refuses over such a reading reads it by this map.
///
/// # Errors
///
/// The meter's row, where the run's certificate ran out.
pub const fn uncertified(
    diag: Option<geom_core::Indeterminate>,
) -> Result<geom_core::Indeterminate, geom_core::Predicate> {
    match diag {
        Some(diag) => Ok(diag),
        None => Err(EndRunRead::Budget.erased()),
    }
}

/// [`uncertified`] as a meeting's fault.
#[must_use]
pub const fn uncertified_fault(diag: Option<geom_core::Indeterminate>) -> MeetFault {
    match uncertified(diag) {
        Ok(diag) => MeetFault::Escalated(diag),
        Err(row) => MeetFault::Unsettled(crate::roots::Unsettled::Meter { row }),
    }
}

/// **Whether every point of `carrier` over `run` is decided on
/// `surface`**: within the band's zero of it. `false` on a surface with no
/// distance here ([`reads`]). Both of the run's ends are read, so `run.root`
/// need not be held on the surface.
pub fn run_on<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    let most = Allowed::fixed(RUN_BUDGET).limit();
    reading(surface, carrier, run, Root::Read, most, band) == RunReading::On
}

/// **What a run of a carrier reads against a surface** ([`run_reading`]):
/// on it throughout, a point of it decided off it, or neither.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunReading {
    /// Every point of the run decided within the band's zero of the
    /// surface: the end rule's certificate.
    On,
    /// A point of the run decided past the band's zero of the surface,
    /// either side.
    Off,
    /// Neither, for the end's own point ([`Run::end`]), which the band
    /// reads in its gap of the surface, with its diagnosis: whatever the
    /// rest of the run reads, it joins no root to the end until that end
    /// is decided.
    EndInGap(geom_core::Indeterminate),
    /// Neither, the end's own point read on: no point of the run found
    /// off, and the run not certified. Its root or a middle read in the
    /// band's gap (with its diagnosis), or its certificate ran out though
    /// every point read was within the band's zero (`None`).
    Uncertified(Option<geom_core::Indeterminate>),
    /// The surface has no distance here ([`reads`]): no run is read, and an
    /// end rule reads its chords alone.
    Unread,
}

/// **[`run_on`], three ways** ([`RunReading`]): what an end rule owes an
/// end turns on it, a meeting where the run is on, none where it is
/// decided off, and a refusal where it is neither and the root's place
/// turns on it.
///
/// `run.root` is held on the surface ([`Run`]), and a line's run that
/// [`ConvexLine`] reads rests on that: the root's own point is not read, so
/// a root enclosed over a long stretch of a line at a shallow tilt is
/// joined as the exact root is. Any other run reads it.
///
/// A conic's or a spline's run on a cone is read by the cone's reach over
/// that run ([`reach_over`]), and near the apex, where that is no length, by
/// how far the run goes alone.
pub fn run_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    let most = Allowed::fixed(RUN_BUDGET).limit();
    reading(surface, carrier, run, Root::Held, most, band)
}

/// Whether a reader holds a run's root on the surface, or reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Root {
    Held,
    Read,
}

/// Whether a point's distance from `surface` along `carrier` is read here
/// ([`height`]): on every surface of one reach, on a cone, and along a line
/// on a spheroid, whose reach no run of another carrier has yet.
fn reads<T: Real>(surface: &geom::Surface<T>, carrier: &geom::Curve3<T>) -> bool {
    use geom::SurfaceKind::{Cone, Spheroid};
    let kind = surface.kind();
    reach(surface).is_some() || kind == Cone || kind == Spheroid && carrier.as_line().is_some()
}

/// A run read at its ends ([`ends_then`]) and then between them
/// ([`between_ends`]). A root held is not read where [`ConvexLine`] needs
/// no more than that. `most` is the pieces the walk between them may read.
fn reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    root: Root,
    most: usize,
    band: Band,
) -> RunReading {
    if !reads(surface, carrier) {
        return RunReading::Unread;
    }
    let line = ConvexLine::of(surface, carrier);
    let dist = |q| height(surface, q);
    let read_root = !(root == Root::Held && line.is_some());
    let ends = (run.end, read_root.then_some(run.root));
    let pieces = || {
        let rho = reach_over(surface, carrier, (run.root, run.end), band);
        walk_within(dist, rho, carrier, run, most, band)
    };
    let inner = |open| between_ends(line, (run, root), pieces, open, band);
    ends_then(dist, carrier, ends, inner, band)
}

/// **What lies between a run's ends, neither read off**: a line's in
/// closed form where it has one ([`ConvexLine::run`]), any other run's by
/// its `pieces`. `open` is the reading of an end in the band's gap.
fn between_ends<T: Decide>(
    line: Option<ConvexLine<T>>,
    run: (Run<T>, Root),
    pieces: impl FnOnce() -> Between,
    open: Option<geom_core::Indeterminate>,
    band: Band,
) -> Between {
    line.map_or_else(pieces, |line| line.run(run, open, band))
}

/// [`along`] where the surface has a reach, undecided where not.
fn walk_within<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<Nearest<T>>,
    rho: Option<MedialDistance<T>>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    most: usize,
    band: Band,
) -> Between {
    rho.map_or(Between::Undecided(None), |rho| {
        along(dist, rho, carrier, run.ascending(), most, band)
    })
}

/// **A line posed against a surface its signed distance from which is
/// convex along it**, or on a cone along each side of its apex
/// ([`ConeLine::run`]): over a run that distance is greatest at an end, and
/// least at one point ([`Stretch`]).
/// [`ConvexLine::of`] is the one list of the surfaces. An elliptic
/// cylinder's is convex too and is not on it, since where it is least has no
/// closed form.
#[derive(Clone, Copy)]
enum ConvexLine<T: Real> {
    /// Affine off a plane: least at an end too.
    Plane,
    Cylinder {
        line: geom::Line<T>,
        axis: geom::Line<T>,
        radius: T,
    },
    Sphere {
        line: geom::Line<T>,
        center: Point3<T>,
        radius: T,
    },
    Cone(ConeLine<T>),
    Spheroid(SpheroidLine<T>),
}

impl<T: Decide> ConvexLine<T> {
    /// `None` for any other carrier or surface.
    fn of(surface: &geom::Surface<T>, carrier: &geom::Curve3<T>) -> Option<Self> {
        let line = carrier.as_line()?;
        match *surface {
            geom::Surface::Plane { .. } => Self::on_plane(carrier),
            geom::Surface::Cylinder { frame, radius, .. } => Some(Self::Cylinder {
                line,
                axis: geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                },
                radius: radius.get(),
            }),
            geom::Surface::Sphere { frame, radius, .. } => Some(Self::Sphere {
                line,
                center: frame.origin(),
                radius: radius.get(),
            }),
            geom::Surface::Cone(cone) => {
                let axis = geom::Line {
                    origin: cone.apex(),
                    dir: cone.axis_unit(),
                };
                Some(Self::Cone(ConeLine::new(line, axis, cone.slope())))
            }
            geom::Surface::Spheroid { frame, radii } => {
                Some(Self::Spheroid(SpheroidLine { line, frame, radii }))
            }
            _ => None,
        }
    }

    /// A line against a plane, whichever it is.
    fn on_plane(carrier: &geom::Curve3<T>) -> Option<Self> {
        carrier.as_line().map(|_| Self::Plane)
    }

    /// **The run between its ends, neither read off**, `open` the reading
    /// of one in the band's gap.
    fn run(
        self,
        (run, root): (Run<T>, Root),
        open: Option<geom_core::Indeterminate>,
        band: Band,
    ) -> Between {
        use super::line_quadric::{sphere_approach, wall_approach};
        match self {
            Self::Plane => as_the_ends(open),
            Self::Cylinder { line, axis, radius } => {
                let near = wall_approach(line, axis, run.ascending());
                let n = axis.dir.get();
                let turned = line.dir.get().cross(n);
                let from_axis = |t| (point(line, t) - axis.origin).cross(n);
                Stretch {
                    run,
                    root,
                    free: near.free,
                    least: near.least - radius,
                    dist: |t| from_axis(t).norm() - radius,
                    slope: Some(|t| from_axis(t).normalize().dot(turned)),
                    lowest: || None,
                }
                .read(open, band)
            }
            Self::Sphere {
                line,
                center,
                radius,
            } => {
                let near = sphere_approach(line, center, run.ascending());
                let from = |t| point(line, t) - center;
                Stretch {
                    run,
                    root,
                    free: near.free,
                    least: near.least - radius,
                    dist: |t| from(t).norm() - radius,
                    slope: None::<fn(T) -> T>,
                    lowest: || None,
                }
                .read(open, band)
            }
            Self::Cone(cone) => cone.run((run, root), open, band),
            Self::Spheroid(egg) => egg.run((run, root), open, band),
        }
    }
}

/// A line against a spheroid.
#[derive(Clone, Copy)]
struct SpheroidLine<T: Real> {
    line: geom::Line<T>,
    frame: geom::Frame<T>,
    radii: geom::SpheroidRadii<T>,
}

impl<T: Decide> SpheroidLine<T> {
    /// **The run on the spheroid**, which is convex: it lies behind each of
    /// its tangent planes, so a point's signed distance is no less than its
    /// height over any of them, and that is affine along the line. The run
    /// stays where a plane, or the two at its ends, hold it no farther than
    /// the zero under (`EndRunRead::Run`):
    ///
    /// - the plane beside its point nearest the line's vertex, whose image is
    ///   nearest the centre ([`geom::ToSphere`]), the deepest to first order,
    ///   or the pole's plane where that point is deep inside;
    /// - the planes beside its root and its end, the higher of the two, each
    ///   followed to the other. Which of them is the farther out is not asked,
    ///   so each order is bounded apart: a root enclosed over a long stretch
    ///   to one side of the vertex joins as the exact one does. A held root
    ///   is on the surface wherever it is enclosed.
    ///
    /// The run leaves where the nearest point is off (`EndRunRead::At`).
    fn run(
        self,
        (run, root): (Run<T>, Root),
        open: Option<geom_core::Indeterminate>,
        band: Band,
    ) -> Between {
        let Self { line, frame, radii } = self;
        // The distance, the height over the plane beside it and its rate.
        let beside = |t: T| {
            let p = point(line, t);
            let (dist, foot, normal) = geom::cover::beside_spheroid(frame, radii, p);
            (dist, (p - foot).dot(normal), line.dir.get().dot(normal))
        };
        let zero = T::zero();
        let falls = |rate: T, by: T| (rate * by).min(zero);
        let (w, d) = geom::ToSphere::of(frame, radii).line(line);
        let vertex = zero - w.dot(d) / d.norm_squared();
        let (lo, hi) = run.ascending();
        let nearest = vertex.max(lo).min(hi);
        let (least, height, rate) = beside(nearest);
        let at_nearest = height + falls(rate, lo - nearest).min(falls(rate, hi - nearest));
        let (_, at_root, root_rate) = beside(run.root);
        let (_, at_end, end_rate) = beside(run.end);
        let at_root = if root == Root::Held { zero } else { at_root };
        let higher = |to_end: T| {
            (at_root + falls(root_rate, to_end)).max(at_end + falls(end_rate, zero - to_end))
        };
        let to_end = run.end - run.root;
        let at_ends = higher(to_end.max(zero)).min(higher(to_end.min(zero)));
        let holds = |bound| matches!(run_piece(bound, band), Ok(Sign::Zero | Sign::Positive));
        if holds(at_nearest) || holds(at_ends) {
            return as_the_ends(open);
        }
        match run_point(least, band) {
            Ok(Sign::Positive | Sign::Negative) => Between::Leaves,
            Ok(Sign::Zero) => Between::Undecided(open),
            Err(diag) => Between::Undecided(open.or(Some(diag))),
        }
    }
}

/// A run whose ends say the whole of it: it stays, or is undecided where
/// `open` is an end's reading in the gap.
fn as_the_ends(open: Option<geom_core::Indeterminate>) -> Between {
    open.map_or(Between::Stays, |diag| Between::Undecided(Some(diag)))
}

/// The line's point at `t`.
fn point<T: Real>(line: geom::Line<T>, t: T) -> Point3<T> {
    line.origin + line.dir.get() * t
}

/// **A stretch of a line's run along which its signed distance from a
/// surface, `dist`, is convex**, `slope` its rate along the line.
struct Stretch<T, D, S, L> {
    run: Run<T>,
    root: Root,
    /// The parameter where the whole line's distance is least, wherever
    /// the stretch stands: no finite number where the line has no such
    /// point, or is not told from one with none.
    free: T,
    /// The distance at the stretch's point nearest `free`.
    least: T,
    dist: D,
    /// The distance's rate, where a line can have no `free`: about a sphere
    /// every line has one.
    slope: Option<S>,
    /// The whole line's least distance, where the reader has it.
    lowest: L,
}

impl<T: Decide, D: Fn(T) -> T, S: Fn(T) -> T, L: FnOnce() -> Option<T>> Stretch<T, D, S, L> {
    /// **What the stretch reads, neither end off**, `open` the reading of
    /// one in the band's gap. It is off where its least point is
    /// (`EndRunRead::At`), and as its ends are where that point is
    /// on. Over an enclosure that point can read in the gap though every
    /// line enclosed decides it. The stretch is as its ends are there too
    /// where `free` is decided to one side of both the root and the end
    /// (`EndRunRead::Nearest`), the distance being monotone between
    /// them, or where the whole line's least distance is no more than the
    /// band's zero under the surface.
    ///
    /// A line with no `free` (parallel to a cylinder's axis, as steep as a
    /// cone) stands nowhere under its tangent at either end. The stretch is
    /// as its ends are where one of the two tangents, followed to the other
    /// end, falls no farther than the zero under the surface
    /// (`EndRunRead::Run`), or where the stretch is too short to fall
    /// that far, the distance changing by no more than the length moved: a
    /// stretch of no length at a cone's apex has no tangent.
    fn read(self, open: Option<geom_core::Indeterminate>, band: Band) -> Between {
        let Run { root, end } = self.run;
        let not_under = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Zero | Sign::Positive));
        if !self.free.is_bounded() {
            let end_dist = (self.dist)(end);
            let short = run_piece(end_dist - (end - root).abs(), band);
            let mut bounds = vec![short];
            if let Some(slope) = self.slope {
                let tangent = |at: T, dist: T, to: T| {
                    run_piece(dist + (slope(at) * (to - at)).min(T::zero()), band)
                };
                let root_dist = match self.root {
                    Root::Held => T::zero(),
                    Root::Read => (self.dist)(root),
                };
                bounds.extend([tangent(end, end_dist, root), tangent(root, root_dist, end)]);
            }
            if bounds.iter().any(not_under) {
                return as_the_ends(open);
            }
            // Where each falls past the band there is no diagnosis but an
            // end's ([`Between::Undecided`]).
            let why = bounds.into_iter().find_map(Result::err);
            return Between::Undecided(open.or(why));
        }
        let diag = match run_point(self.least, band) {
            Ok(Sign::Zero) => return as_the_ends(open),
            Ok(Sign::Positive | Sign::Negative) => return Between::Leaves,
            Err(diag) => diag,
        };
        let side = |t: T| {
            let past = Margin::of(t - self.free);
            decide(EndRunRead::Nearest, past, band)
        };
        let monotone = matches!(
            (side(root), side(end)),
            (Ok(Sign::Positive), Ok(Sign::Positive)) | (Ok(Sign::Negative), Ok(Sign::Negative))
        );
        if monotone || (self.lowest)().is_some_and(|least| not_under(&run_point(least, band))) {
            as_the_ends(open)
        } else {
            Between::Undecided(open.or(Some(diag)))
        }
    }
}

/// **A line against a cone**: over the plane through the apex square to
/// the axis it stands `h₀ + σt` high, and it crosses the axis at `s`.
#[derive(Clone, Copy)]
struct ConeLine<T: Real> {
    line: geom::Line<T>,
    /// The cone's axis from its apex.
    axis: geom::Line<T>,
    slope: geom::ConeSlope<T>,
    sin: T,
    cos: T,
    /// `s`, the line's rate across the axis.
    across: T,
    /// `σ`, its rate along it.
    along: T,
    /// `h₀`.
    height: T,
}

/// A point of a line as a cone reads it.
struct FromAxis<T> {
    /// `ρ`, its distance from the axis.
    rho: T,
    /// `b = ρ·ρ′`, that distance's rate along the line times itself.
    turned: T,
}

impl<T: Decide> ConeLine<T> {
    fn new(line: geom::Line<T>, axis: geom::Line<T>, slope: geom::ConeSlope<T>) -> Self {
        let (sin, cos) = slope.sin_cos();
        let (d, n) = (line.dir.get(), axis.dir.get());
        Self {
            line,
            axis,
            slope,
            sin,
            cos,
            across: d.cross(n).norm(),
            along: d.dot(n),
            height: (line.origin - axis.origin).dot(n),
        }
    }

    fn height_at(&self, t: T) -> T {
        self.height + self.along * t
    }

    fn about_axis(&self, t: T) -> FromAxis<T> {
        let n = self.axis.dir.get();
        let from = (point(self.line, t) - self.axis.origin).cross(n);
        FromAxis {
            rho: from.norm(),
            turned: from.dot(self.line.dir.get().cross(n)),
        }
    }

    /// The point's elevation from the nearer nappe, the double cone's
    /// distance, as a run's ends are read ([`foot`]).
    fn dist(&self, t: T) -> T {
        crate::implicit::elevation_from_apex(self.axis, self.slope, None, point(self.line, t))
    }

    /// **The run on the cone.** From one nappe the elevation is convex
    /// along the line. So a run whose ends both stand to one side of the
    /// plane through the apex square to the axis, past the band, is one
    /// [`Stretch`]. Any other is split where the line crosses that plane,
    /// the crossing read (`EndRunRead::At`) and each side of it a
    /// stretch. Which nappe a side stands on is not asked: with the
    /// parameter climbing, the line nears the plane at `|σ|` before the
    /// crossing and leaves it so after. A run through the apex stays where
    /// it is on the cone throughout.
    ///
    /// Which of the two readings is taken is a choice
    /// (`EndRunRead::Apex`), and what rests on it is ledger row F70.
    ///
    /// A line level with the plane, or not told from one, names no
    /// crossing, and is read by its ends where they bound it
    /// ([`Self::level`]). One lying in the plane always is. Otherwise a
    /// level line crosses beyond the run, and stands to one side of the
    /// run's nearer end; over an enclosure the crossing is the whole run.
    fn run(
        &self,
        (run, root): (Run<T>, Root),
        open: Option<geom_core::Indeterminate>,
        band: Band,
    ) -> Between {
        let side = |t: T| {
            let height = Margin::of(self.height_at(t));
            k_stats::steer_at(EndRunRead::Apex, height, "F70", band)
        };
        match (side(run.root), side(run.end)) {
            (k_stats::Pick::Positive, k_stats::Pick::Positive) => {
                return self.on_side(self.along, (run, root), open, band);
            }
            (k_stats::Pick::Negative, k_stats::Pick::Negative) => {
                return self.on_side(T::zero() - self.along, (run, root), open, band);
            }
            _ => {}
        }
        let crossing = T::zero() - self.height / self.along;
        // Over a box these bounds are tighter than the end's own reading,
        // so an end read in the gap can stand here: it joins neither way.
        if !crossing.is_bounded() && self.level(run, band) {
            return as_the_ends(open);
        }
        let (lo, hi) = run.ascending();
        let at = crossing.max(lo).min(hi);
        let open = match run_point(self.dist(at), band) {
            Ok(Sign::Zero) => open,
            Ok(Sign::Positive | Sign::Negative) => return Between::Leaves,
            Err(diag) => open.or(Some(diag)),
        };
        // Each side from the crossing outward.
        let stretch = |climb: T, end: T| {
            let run = Run { root: at, end };
            self.on_side(climb, (run, Root::Read), open, band)
        };
        let rate = self.along.abs();
        let sides = (stretch(T::zero() - rate, lo), stretch(rate, hi));
        match sides {
            (Between::Leaves, _) | (_, Between::Leaves) => Between::Leaves,
            (Between::Stays, other) | (other, _) => other,
        }
    }

    /// **Whether the ends of a run hold it on the cone, its crossing of the
    /// apex's plane not placed**: the line level with the plane or not told
    /// from one that is. The elevation is `ρ·cos α − |h|·sin α`, and `ρ` is
    /// convex along a line. So it is nowhere over the greater `ρ·cos α` of
    /// the run's ends, less the least `|h|·sin α`, and nowhere under the cone
    /// by more than the greatest; and nowhere farther from the end's than the
    /// run is long.
    fn level(&self, run: Run<T>, band: Band) -> bool {
        let [from, to] = [run.root, run.end].map(|t| (self.about_axis(t).rho, self.height_at(t)));
        let (length, end) = ((run.end - run.root).abs(), self.dist(run.end));
        let most = from.1.abs().max(to.1.abs());
        let least = most - (to.1 - from.1).abs();
        let over = from.0.max(to.0) * self.cos - least * self.sin;
        let under = T::zero() - most * self.sin;
        let over = run_piece(over.min(end + length), band);
        let under = run_piece(under.max(end - length), band);
        matches!(over, Ok(Sign::Zero | Sign::Negative))
            && matches!(under, Ok(Sign::Zero | Sign::Positive))
    }

    /// `√(s²cos²α − climb²sin²α)`, which the line's elevation turns on: of
    /// less than nothing where the line is steeper than the cone, one
    /// parallel to the axis (`s = 0`) among them.
    fn turn(&self, climb: T) -> T {
        ((self.across * self.cos).powi(2) - (climb * self.sin).powi(2)).sqrt()
    }

    /// `s·m`, `m` the distance between the line and the axis.
    fn moment(&self) -> T {
        let from = self.line.origin - self.axis.origin;
        from.cross(self.line.dir.get())
            .dot(self.axis.dir.get())
            .abs()
    }

    /// **Where the line's elevation is least**, its height over a nappe
    /// climbing at `climb`: at `t₀ + m·climb·sin α / (s·turn)`, `t₀` its
    /// nearest approach to the axis. No finite number where it has no such
    /// point: `s` is nothing only where `turn` is of less than nothing.
    fn least_at(&self, climb: T) -> T {
        let (d, n) = (self.line.dir.get(), self.axis.dir.get());
        let from = self.line.origin - self.axis.origin;
        let nearest = T::zero() - from.cross(n).dot(d.cross(n)) / self.across.powi(2);
        nearest + self.moment() * climb * self.sin / (self.across.powi(2) * self.turn(climb))
    }

    /// **The line's least elevation, read from its point at `t`** by how
    /// far it falls from there: with `ρ` that point's distance from the axis
    /// and `b = ρ·ρ′`, by
    /// `(b·cos α − ρ·climb·sin α)² / (s²ρ·cos α − b·climb·sin α + s·m·turn)`.
    /// So it rounds as the point's own elevation does. The closed form with
    /// no point in it is a quotient by `s`, and a line along a needle cone
    /// crosses the axis slowly.
    fn lowest(&self, climb: T, t: T) -> T {
        let FromAxis { rho, turned } = self.about_axis(t);
        let falling = turned * self.cos - rho * climb * self.sin;
        let over = self.across.powi(2) * rho * self.cos - turned * climb * self.sin
            + self.moment() * self.turn(climb);
        self.dist(t) - falling.powi(2) / over
    }

    /// **A stretch of the line on one side of the apex's plane**, its
    /// height over its nappe climbing at `climb`.
    fn on_side(
        &self,
        climb: T,
        (run, root): (Run<T>, Root),
        open: Option<geom_core::Indeterminate>,
        band: Band,
    ) -> Between {
        let free = self.least_at(climb);
        let (lo, hi) = run.ascending();
        Stretch {
            run,
            root,
            free,
            least: self.dist(free.max(lo).min(hi)),
            dist: |t| self.dist(t),
            slope: Some(|t| {
                let FromAxis { rho, turned } = self.about_axis(t);
                turned / rho * self.cos - climb * self.sin
            }),
            // From the end: a split side's root is the crossing, where the
            // line may meet the axis.
            lowest: || Some(self.lowest(climb, run.end)),
        }
        .read(open, band)
    }
}

/// **The carrier's point at `t` read by its distance from the surface**:
/// on within the band's zero, off past it, [`RunReading::EndInGap`] in
/// its gap, and [`RunReading::Unread`] on a surface with no distance here
/// ([`reads`]). A line's height over a plane is read off its stored terms, as
/// its pose reads it ([`crate::within_band::line_height`]).
pub(super) fn end_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t: T,
    band: Band,
) -> RunReading {
    if !reads(surface, carrier) {
        return RunReading::Unread;
    }
    let dist = match (surface, carrier) {
        (geom::Surface::Plane { frame }, geom::Curve3::Line(line)) => {
            let from_plane = [line.origin - frame.origin(), line.dir.get(), frame.axis()];
            Some(crate::within_band::line_height(from_plane, t))
        }
        _ => height(surface, carrier.eval(t)).map(|at| at.least),
    };
    dist.map_or(RunReading::Unread, |dist| end_at(dist, band))
}

/// [`end_reading`] of a point at distance `dist` from the surface.
fn end_at<T: Decide>(dist: T, band: Band) -> RunReading {
    match decide(EndRunRead::At, Margin::of(dist), band) {
        Ok(Sign::Zero) => RunReading::On,
        Ok(Sign::Positive | Sign::Negative) => RunReading::Off,
        Err(diag) => RunReading::EndInGap(diag.erased()),
    }
}

/// [`run_on`] the plane through `origin` with unit normal `normal`. A
/// line is read at its two ends ([`ConvexLine`]).
pub(crate) fn run_on_plane<T: Decide>(
    (origin, normal): (Point3<T>, Vec3<T>),
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    let dist = |q: Point3<T>| {
        let dist = (q - origin).dot(normal);
        Some(Nearest::at((dist, q - normal * dist, normal)))
    };
    let line = ConvexLine::on_plane(carrier);
    let rho = MedialDistance::Unbounded;
    let pieces = || along(dist, rho, carrier, run.ascending(), JOIN_BUDGET, band);
    let inner = |open| between_ends(line, (run, Root::Read), pieces, open, band);
    ends_then(dist, carrier, (run.end, Some(run.root)), inner, band) == RunReading::On
}

/// A circle's centre, read through its readings: its point at `0`, back
/// along its seam by its radius.
fn circle_centre<T: Real>(circle: &geom::Circle<T>) -> Point3<T> {
    use geom::Conic;
    circle.point_at(T::zero()) - circle.u_ref() * circle.radius()
}

/// The cylinder over a circle: its own frame's axis and seam, its radius.
/// `None` where the frame or the radius is not decided.
fn cylinder_over<T: Decide>(circle: &geom::Circle<T>, band: Band) -> Option<geom::Surface<T>> {
    let motion = geom_core::RigidMotion::from_aim_and_reference(
        circle_centre(circle),
        circle.axis_unit(),
        circle.u_ref(),
        WallRead::Frame,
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
        origin,
        normal,
        reference,
        WallRead::Frame,
        band,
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
///   smaller cosine against `n` (`WallRead::Kind`, the difference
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
    if over(circle, n, at, band) {
        cylinder_over(circle, band)
    } else {
        plane_of(circle, band)
    }
}

/// **A line's or a circle's [`wall`], and the surface through it square to
/// that one all along it**: a point's distance from the curve is the root
/// of the sum of the squares of its distances from the two on a line, and
/// at most that on a circle. `None` where [`wall`] has none, and where the
/// second's frame or radius is not decided.
pub fn walls<T: Decide>(
    curve: &geom::Curve3<T>,
    n: Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<[geom::Surface<T>; 2]> {
    let own = wall(curve, n, at, band)?;
    let across = if let Some(line) = curve.as_line() {
        let dir = line.dir.get();
        plane_through(line.origin, dir.cross(n.cross(dir)), dir, band)?
    } else {
        let circle = curve.as_circle()?;
        match own {
            geom::Surface::Plane { .. } => cylinder_over(circle, band)?,
            _ => plane_of(circle, band)?,
        }
    };
    Some([own, across])
}

/// The plane a circle lies in, positive along its axis.
fn plane_of<T: Decide>(circle: &geom::Circle<T>, band: Band) -> Option<geom::Surface<T>> {
    plane_through(
        circle_centre(circle),
        circle.axis_unit().get(),
        circle.u_ref(),
        band,
    )
}

/// Whether the cylinder over the circle is squarer than its plane to a
/// face with unit normal `n` at the circle's point `at` ([`wall`]).
fn over<T: Decide>(circle: &geom::Circle<T>, n: Vec3<T>, at: Point3<T>, band: Band) -> bool {
    let axis = circle.axis_unit().get();
    let radial = (at - circle_centre(circle)).normalize();
    let arm = crate::curvature_arm::circle_curvature_arm(circle);
    let tilt = axis.dot(n).abs() - radial.dot(n).abs();
    matches!(
        decide(WallRead::Kind, Margin::levered(tilt, arm), band),
        Ok(Sign::Positive)
    )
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
pub fn departure_from_curve<N: geom_core::Names, T: crate::ScalarLanes>(
    names: DepartureNames<N>,
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    bound: &geom::Curve3<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal<N::Escalation>> {
    let (t0, t1) = span.params();
    let at = span.carrier().eval(match from {
        crate::curve_pair::SpanEnd::Start => t0,
        crate::curve_pair::SpanEnd::Stop => t1,
    });
    let surface = wall(bound, n, at, band).ok_or(DepartureRefusal::Unread)?;
    departure(names, span, from, &surface, band)
}

/// **Whether every point of `carrier` over `run` is decided on the curve
/// `other`** (a line or a circle):
/// the end rule's run for two curves (`curve_pair::meet`).
///
/// **Of two lines the run is read at its two ends** (`EndRunRead::Run`), the
/// greater of the two distances. A line's distance from a line is convex, so
/// both ends within the zero put the whole run there, whatever the angle.
/// The root's offset is the end's and the run's length by the directions'
/// turn. So a root placed over a small angle, off by a vertex's rounding over
/// the angle's sine, is off the other line by that rounding alone. Neither
/// end speaks for the other: the root can be a refined place, and the end
/// can be one named by the other curve's end beside it.
///
/// Off any other pair, a point's distance from a curve has no bounded second
/// derivative at the curve, so it is read as two distances that have one:
/// from a plane `P` holding `other` and the run, and, within `P`, from
/// `other`'s extrusion square to `P` (a plane through a line, the cylinder
/// over a circle, whose reach is its radius). A point within `ζ/√2` of each
/// lies within `ζ` of the curve, so each is certified ([`run_on_plane`],
/// [`run_on`]'s reading in [`JOIN_BUDGET`] pieces, or a conic's from a plane at
/// its crests) on the
/// band narrowed by `√2`. `P` is a circle's own plane; for a line, the
/// plane through it square to a conic run's (`EndRunRead::Plane`).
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
            && cylinder_over(circle, band).is_some_and(|wall| {
                reading(&wall, carrier, run, Root::Read, JOIN_BUDGET, narrow) == RunReading::On
            });
    }
    let Some(line) = other.as_line() else {
        return false;
    };
    let d = line.dir.get();
    if let Some(own) = carrier.as_line() {
        let square = |w: Vec3<T>| d.cross(w.cross(d));
        let turn = square(own.dir.get());
        let end = square(carrier.eval(run.end) - line.origin);
        let root = end + turn * (run.root - run.end);
        let most = end.norm().max(root.norm());
        let walk = || {
            if run_piece_within(most, band) {
                Between::Stays
            } else {
                Between::Undecided(None)
            }
        };
        return recorded_run(|| superseded(walk)) == Between::Stays;
    }
    // `P`'s normal, square to the line: a conic run's own plane normal with
    // its part along the line taken off.
    let Some(conic) = carrier.conic() else {
        return false;
    };
    let axis = conic.axis_unit().get();
    let n = axis - d * axis.dot(d);
    // A conic square to the line names no plane: not certified. It is read by
    // how far the whole conic goes along the line, so what is refused holds no
    // run of the line longer than `Kε`.
    let (u, v) = conic.semi_diameters();
    let (u, v) = (u.dot(d), v.dot(d));
    let along = (u.powi(2) + v.powi(2)).sqrt() * T::from_f64(2.0);
    if !matches!(
        decide(EndRunRead::Plane, Margin::of(along), band),
        Ok(Sign::Positive)
    ) {
        return false;
    }
    let n = n.normalize();
    on_plane(line.origin, n) && on_plane(line.origin, d.cross(n).normalize())
}

/// **What a run reads against a surface or a plane** ([`RunReading`]): its ends,
/// then `pieces` for what lies between them, handed the reading of an end in the
/// band's gap where there is one. `dist` is a point's nearest of the object, and
/// `root` `None` where the reader holds that on it.
///
/// The run's two ends
/// are read first, the end asked about before the root
/// ([`geom_core::k_stats::read_in_turn`], `EndRunRead::Off`):
/// - an end decided off the surface makes the run [`RunReading::Off`],
///   whatever the other reads.
///   The order moves no answer, only the cost: either end off makes the
///   run off, and where neither is, both were read. The end is asked
///   first because it answers far oftener, and because over a box the
///   root is the dear one to read: its carrier's point, evaluated at the
///   root's enclosure, against the surface it was solved on. The ends are
///   the two parameters as they are held, never their least and greatest,
///   which over a box are neither end where one enclosure holds the
///   other;
/// - with both ends decided within the zero, what lies between them is
///   read, as below: an uncertified run is
///   [`RunReading::Uncertified`], and the end rule refuses on it;
/// - with an end in the band's gap, what lies between is read too: that may
///   certify the run within the zero, a closer reading than the
///   end's own, and the answer is the run's, which leaves nothing of the
///   end's reading open ([`recorded_run`]). An uncertified run with an end
///   in the gap carries that end's
///   escalation over any found between: the run is decided off once that end
///   is, so its reading is the one a tolerance must decide. Where that is
///   [`Run::end`], the run reads [`RunReading::EndInGap`].
///
/// What lies between answers as [`between_ends`] does: `Stays` is
/// [`RunReading::On`], `Leaves` [`RunReading::Off`], and `Undecided`
/// [`RunReading::Uncertified`] with the same diagnosis. So
/// [`RunReading::Off`] is a point decided off and nothing else.
fn ends_then<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<Nearest<T>>,
    carrier: &geom::Curve3<T>,
    (end, root): (T, Option<T>),
    pieces: impl FnOnce(Option<geom_core::Indeterminate>) -> Between,
    band: Band,
) -> RunReading {
    // The run's ends, one question: is either decided off the surface.
    // An end in the band's gap decides nothing either way: the run is read
    // on its pieces, and an uncertified run carries that end's escalation
    // (C5: a run with a point in the gap, an end included, joins neither
    // way).
    let ended = |ending| Err(Ended { ending, report: () });
    let mut gap_end = None;
    let read = recorded_run(|| {
        let off = k_stats::read_in_turn(EndRunRead::Off, [end].into_iter().chain(root), |t| {
            let read = dist(carrier.eval(t)).map(|at| end_at(at.least, band));
            Ok::<_, core::convert::Infallible>(match read {
                Some(RunReading::Off) => Ok(Sign::Positive),
                Some(RunReading::EndInGap(diag)) => ended(AttemptEnd::Undecided(diag)),
                Some(RunReading::On | RunReading::Unread | RunReading::Uncertified(_)) | None => {
                    ended(AttemptEnd::Unread)
                }
            })
        });
        gap_end = match off {
            Ok(Ok(_)) => return Between::Leaves,
            // reader_door: refusal — an end in the gap is the uncertified run's diagnosis, which a refusal over the run quotes; its escalation stands with the undecided run, and the pieces are still read
            Ok(Err(Unanswered::Escalated {
                escalation,
                attempts,
            })) => {
                // The question's escalation is its first undecided attempt's.
                let the_ends = matches!(attempts.first(), Some((AttemptEnd::Undecided(_), ())));
                Some((escalation, the_ends))
            }
            Ok(Err(_)) => None,
            Err(never) => match never {},
        };
        // What the end rule refuses on is the diagnosis that it is handed.
        superseded(|| pieces(gap_end.map(|(diag, _)| diag)))
    });
    match (read, gap_end) {
        (Between::Stays, _) => RunReading::On,
        (Between::Leaves, _) => RunReading::Off,
        (Between::Undecided(_), Some((diag, true))) => RunReading::EndInGap(diag),
        (Between::Undecided(_), Some((diag, false))) => RunReading::Uncertified(Some(diag)),
        (Between::Undecided(diag), None) => RunReading::Uncertified(diag),
    }
}

/// **A circle's or an ellipse's run against a plane, read where it stands
/// highest and lowest** ([`Between`]); `dist` a point's signed distance from
/// the plane with its normal, `semi` the conic's conjugate semi-diameters.
///
/// Along the conic the distance is one wave about the centre's. At the run's
/// middle it reads `at`; there the wave is `C` and its rate `D`, a quarter turn
/// apart, so it swings by `s = √(C² + D²)`. At `u` past the middle, on the side
/// it rises to, it stands `2·sin(u/2)·(|D|·cos(u/2) − C·sin(u/2))` over `at`.
/// Over a run that goes `h ≤ π` to either side that is greatest at the crest,
/// `s − C`, or at the end where the crest is past it: where the tangent of the
/// crest's half angle, `|D|/(s + C)` or `(s − C)/|D|`, is over `tan(h/2)`. The
/// least is the greatest of the wave turned over.
///
/// **A far centre costs no digits**: `s` and `C` may be as large as the conic
/// and their difference as small as the run, so it is read by
/// [`over_anchor`](geom::curves::conic::over_anchor), and the choice by half
/// angles. [`ArcWindow`](geom::curves::boxes::ArcWindow) and the extent of an arc
/// held on its own point read the same wave by the cosines of whole angles, which
/// place the crest to a rounding of the radius
/// (`work/pcert/harmonic-range-and-harmonic-span-box-are-two-ranges-of-one-harmonic.md`).
///
/// **Over a box** which of the two stands is a choice of value and no verdict
/// ([`Real::select_le_zero`]), and where it is open the distance is the hull of
/// both: each is a point of the run at every member that takes it. About a plane
/// level with the conic the crest is then the whole conic's, however short the
/// run, so the rise is held to what the run can hold: not under zero, the middle
/// being a point of the run, nor over `2·sin(h/2)·(|D| + max(−C, 0)·sin(h/2))`,
/// which no `u ≤ h` passes.
///
/// **The run is read as one piece first** ([`Pieces::read`]), and what that
/// says stands. A run of next to no length is held to the plane by it, where a
/// zero by form would be lost in the choice above. Of any other the greatest and
/// the least are read (`EndRunRead::At`):
/// - either decided off makes the run off;
/// - both within the zero hold the whole run there;
/// - else it is undecided, with the first reading in the gap, the middle's
///   before theirs.
pub(super) fn at_the_crests<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<Nearest<T>>,
    carrier: &geom::Curve3<T>,
    semi: (Vec3<T>, Vec3<T>),
    run: (T, T),
    band: Band,
) -> Between {
    let whole = Pieces::over(&dist, MedialDistance::Unbounded, carrier, run, band);
    // A bound that does not hold the run is left open here, and the crests answer
    // without it. That it stands beside no answer is the caller's to hold: every
    // one of [`along`] is under [`recorded_run`], which keeps a definite answer
    // alone. Nor is it owed a smaller box where the crests are in the gap at every
    // member: so is the run's farthest point, and the bound is no less.
    let middle = match whole.read(run, &mut Wanting::default()) {
        Piece::Off => return Between::Leaves,
        Piece::Unread => return Between::Undecided(None),
        Piece::Settled(gap) => {
            return gap.map_or(Between::Stays, |gap| Between::Undecided(Some(gap)));
        }
        Piece::Open(gap) => gap,
    };
    let mid = geom::mid_param(run.0, run.1);
    // The two lengths of a plane's distance are one.
    let Some(Nearest {
        least: at, normal, ..
    }) = dist(carrier.eval(mid))
    else {
        return Between::Undecided(None);
    };
    let off = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Positive | Sign::Negative));
    let (along_u, along_v) = (semi.0.dot(normal), semi.1.dot(normal));
    let swing = (along_u.powi(2) + along_v.powi(2)).sqrt();
    let (sin, cos) = mid.sin_cos();
    let wave = along_u * cos + along_v * sin;
    let rate = (along_v * cos - along_u * sin).abs();
    let half = ((run.1 - run.0) * T::from_f64(0.5)).min(T::pi());
    let (sin_half, cos_half) = (half * T::from_f64(0.5)).sin_cos();
    // The greatest of a distance that is `at` at the middle, its wave `here`
    // there. Each candidate is its rise from the middle, and no term is a
    // difference of two as large as the conic.
    let greatest = |at: T, here: T| {
        let crest = geom::curves::conic::over_anchor(swing, here, rate);
        let end = T::from_f64(2.0) * sin_half * (rate * cos_half - here * sin_half);
        // The crest's half angle less the end's, spelled so that neither sum
        // cancels.
        let near = rate * cos_half - (swing + here) * sin_half;
        let far = (swing - here) * cos_half - rate * sin_half;
        let past = here.select_le_zero(far, near);
        let falling = (T::zero() - here).max(T::zero());
        let most = T::from_f64(2.0) * sin_half * (rate + falling * sin_half);
        at + past.select_le_zero(crest, end).max(T::zero()).min(most)
    };
    let none = T::zero();
    let highest = run_point(greatest(at, wave), band);
    if off(&highest) {
        return Between::Leaves;
    }
    let lowest = run_point(none - greatest(none - at, none - wave), band);
    if off(&lowest) {
        return Between::Leaves;
    }
    match highest.and(lowest) {
        Ok(_) => Between::Stays,
        Err(diag) => Between::Undecided(Some(middle.unwrap_or(diag))),
    }
}

/// **What lies between a run's ends, neither read off** ([`Between`]): a
/// conic's against a plane at its crests ([`at_the_crests`]), any other's by its
/// pieces ([`walk_pieces`]), `most` of them, which a conic on a plane has no use
/// for. A plane is told by its reach: no other surface has an unbounded one
/// ([`reach`]).
fn along<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<Nearest<T>>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    most: usize,
    band: Band,
) -> Between {
    match (rho, carrier.conic()) {
        (MedialDistance::Unbounded, Some(conic)) => {
            at_the_crests(dist, carrier, conic.semi_diameters(), run, band)
        }
        _ => walk_pieces(dist, rho, carrier, run, most, band),
    }
}

/// What one piece of a run reads ([`Pieces::read`]).
enum Piece {
    /// Its middle has no distance.
    Unread,
    /// Its middle is decided off.
    Off,
    /// No point of it is decided off: all within the zero, or, with a
    /// middle in the gap, all within the escalation width.
    Settled(Option<geom_core::Indeterminate>),
    /// Neither, with its middle's reading where that is in the gap.
    Open(Option<geom_core::Indeterminate>),
}

/// What the pieces of one run share ([`walk_pieces`] has the reading).
struct Pieces<'a, T: Real, D> {
    dist: D,
    rho: MedialDistance<T>,
    carrier: &'a geom::Curve3<T>,
    speed: geom_core::SupSpeed<T>,
    bend: T,
    /// The band's zero over its escalation: a bound so scaled is within the
    /// zero where the bound is within the escalation.
    to_zero: T,
    band: Band,
}

impl<'a, T: Decide, D: Fn(Point3<T>) -> Option<Nearest<T>>> Pieces<'a, T, D> {
    fn over(
        dist: D,
        rho: MedialDistance<T>,
        carrier: &'a geom::Curve3<T>,
        run: (T, T),
        band: Band,
    ) -> Self {
        Self {
            dist,
            rho,
            carrier,
            speed: geom::carrier_speed::speed_sup_between(carrier, run.0, run.1),
            bend: geom::carrier_speed::curvature_hi_over(carrier, run),
            to_zero: band.zero_width().at::<T>() / band.escalate_width().at::<T>(),
            band,
        }
    }

    /// Reads one piece. A bound that does not hold it leaves the piece open,
    /// a step of the reader's search ([`search_step`]), and is noted in
    /// `wanting` where it is in the gap.
    fn read(&self, (a, b): (T, T), wanting: &mut Wanting) -> Piece {
        let (band, mid) = (self.band, geom::mid_param(a, b));
        let Some(at) = (self.dist)(self.carrier.eval(mid)) else {
            return Piece::Unread;
        };
        let gap = match run_point(at.least, band) {
            Ok(Sign::Positive | Sign::Negative) => return Piece::Off,
            Err(diag) => Some(diag),
            Ok(Sign::Zero) => None,
        };
        let ell = geom_core::bisect::reach(self.speed, (a, b));
        let velocity = self.carrier.deriv(mid);
        let bound = run_piece_bound(self.rho, self.bend, &at, velocity, ell, band);
        let most = match gap {
            None => bound,
            Some(_) => bound * self.to_zero,
        };
        // The bound is an upper one: past the zero it says nothing of the
        // piece.
        search_step(EndRunRead::Run, || {
            let read = run_piece(most, band);
            wanting.note_undecided(&read);
            matches!(read, Ok(Sign::Zero)).then_some(Piece::Settled(gap))
        })
        .unwrap_or(Piece::Open(gap))
    }
}

/// **The one walk of a run's pieces** ([`Between`]), for the end rule
/// ([`ends_then`]) and for [`between`]: `run` ascending, `dist`
/// a point's signed distance from the surface with the unit normal at its
/// foot, `rho` a lower bound on the surface's reach over the run.
///
/// The pieces are read widest first, a level at a time, on one budget of
/// `most` pieces. A level is read whole or not at all, so a run's
/// reading is alike from either end. A piece reaches at most `ℓ` metres
/// along the curve from its middle ([`geom_core::bisect::reach`] at the
/// carrier's greatest speed over the run), and the greater end of its
/// distance's range ([`piece_range`], its second-order bound taken where
/// the piece is decided clear of the surface's medial axis,
/// `EndRunRead::OffAxis`) bounds it. The speed is
/// [`geom::carrier_speed::speed_sup_between`]'s over the run: on a rational
/// spline that bound is certified at `Interval`; at `f64` it is the same
/// expression in round-to-nearest, not a bound at extreme weights, and the
/// run's certificate is as good as it. Each piece's middle is read
/// (`EndRunRead::At`):
/// - a middle decided off makes the run off;
/// - a middle within the zero settles its piece where the bound is within
///   the zero (`EndRunRead::Run`);
/// - a middle in the gap settles its piece as in the gap where the bound
///   is within the escalation width: no point of it can be decided off;
/// - a middle with no distance makes the run undecided, with no
///   diagnosis: no surface kind has a distance at one point of a run and
///   none at another, so this is a surface with none;
/// - any other piece is halved for the next level.
///
/// A run whose pieces all settle, none in the gap, stays. Otherwise it is
/// undecided ([`Between::Undecided`]), with the first gap reading on the
/// widest level that has one, which may depend on the carrier's
/// direction, or with none.
pub(super) fn walk_pieces<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<Nearest<T>>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    most: usize,
    band: Band,
) -> Between {
    let pieces = Pieces::over(dist, rho, carrier, run, band);
    let mut budget = Budget::new(most);
    let mut level = vec![run];
    let mut widest_gap = None;
    // The bounds in the gap on the last level read, which a run given up
    // rests on.
    let mut wanting = Wanting::default();
    loop {
        if level.is_empty() {
            return widest_gap.map_or(Between::Stays, |gap| Between::Undecided(Some(gap)));
        }
        if budget.left() < level.len() {
            if wanting.undecided().is_some() {
                wanting.rests_in_samples();
            } else {
                rests_on_the_last(EndRunRead::Run);
            }
            return Between::Undecided(widest_gap);
        }
        let mut next = Vec::with_capacity(2 * level.len());
        let mut level_gap = None;
        wanting = Wanting::default();
        let walk = bisect_within(level, &mut budget, |(a, b): (T, T)| {
            match pieces.read((a, b), &mut wanting) {
                Piece::Unread => return Step::Stop(Between::Undecided(None)),
                Piece::Off => return Step::Stop(Between::Leaves),
                Piece::Settled(gap) => level_gap = level_gap.or(gap),
                Piece::Open(gap) => {
                    level_gap = level_gap.or(gap);
                    let mid = geom::mid_param(a, b);
                    next.extend([(a, mid), (mid, b)]);
                }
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

/// **A run read by `walk`, on the record as one question**
/// (`EndRunRead::Throughout`).
///
/// A piece whose bound does not decide is halved, and how far a run is
/// halved is the scalar's: a box halves where a member's bound decides, and
/// one member where another's does. So a definite answer leaves itself on the
/// node and none of the readings on the way to it, the undecided bounds of
/// the pieces halved among them. It rests on none of those, and it is every
/// member's: `Stays` is every piece decided within the zero, or a conic's
/// highest and lowest points on a plane, and `Leaves` is one point of the run
/// decided past it, which each member has one of. A line's
/// run stays by its end and its root, and the root is held: by a reader that
/// decided it already ([`Root::Held`]), and by [`Root::Read`] too where it reads
/// in the band's gap, as one enclosed widely does.
///
/// An undecided run is no answer, and all that `walk` left on the record stands.
/// A walk whose reader refuses on the diagnosis that it is handed, or answers by
/// another reading, leaves its verdicts alone ([`superseded`]).
fn recorded_run(walk: impl FnOnce() -> Between) -> Between {
    let read = k_stats::step(
        "the run is on the object throughout or off it, which the record says once",
        walk,
        |read| !matches!(read, Between::Undecided(_)),
    );
    match read {
        Between::Stays => k_stats::answered(EndRunRead::Throughout, Sign::Zero),
        Between::Leaves => k_stats::answered(EndRunRead::Throughout, Sign::Positive),
        Between::Undecided(_) => {}
    }
    read
}

/// `walk`, its verdicts on the record and nothing that it left open.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a run's walk that its reader refuses on by another diagnosis, or answers past"
)]
fn superseded(walk: impl FnOnce() -> Between) -> Between {
    k_stats::sealed(walk).superseded()
}

/// The upper end of a piece's [`piece_range`], with [`piece_curl`] asked
/// whether the piece is clear of the medial axis: `at` what is nearest its
/// middle, `velocity` the carrier's there, `ell` its half length.
fn run_piece_bound<T: Decide>(
    rho: MedialDistance<T>,
    bend: T,
    at: &Nearest<T>,
    velocity: Vec3<T>,
    ell: T,
    band: Band,
) -> T {
    let curl = piece_curl(rho, bend, at.most, ell, |axis_gap| {
        matches!(
            decide(EndRunRead::OffAxis, Margin::of(axis_gap), band),
            Ok(Sign::Positive)
        )
    });
    let slope = slope_along(UnitVec3::along(at.normal), UnitVec3::along(velocity));
    piece_range(at, slope, ell, curl).1
}

/// Whether a piece whose distance from the surface is at most `bound` is
/// within the band's zero throughout.
fn run_piece_within<T: Decide>(bound: T, band: Band) -> bool {
    matches!(run_piece(bound, band), Ok(Sign::Zero))
}

/// The greatest distance a stretch of a run may stand at, decided.
fn run_piece<T: Decide>(bound: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    decide(EndRunRead::Run, Margin::of(bound), band).map_err(geom_core::Escalation::erased)
}

/// A point of a run's distance from the surface, decided.
fn run_point<T: Decide>(dist: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    decide(EndRunRead::At, Margin::of(dist), band).map_err(geom_core::Escalation::erased)
}

/// Whether a point is decided off the surface, as [`between`] reads one:
/// never on a surface with no distance here.
pub(super) fn off<T: Decide>(surface: &geom::Surface<T>, q: Point3<T>, band: Band) -> bool {
    height(surface, q).is_some_and(|at| {
        matches!(
            run_point(at.least, band),
            Ok(Sign::Positive | Sign::Negative)
        )
    })
}

/// **Whether a span stays on a surface between two of its points**
/// ([`between`]), and what is found between a run's ends
/// ([`between_ends`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Between {
    /// Every point of the run is decided within the band's zero of the
    /// surface.
    Stays,
    /// A point of the run is decided off the surface.
    Leaves,
    /// Neither: no point found off, and the run not certified. With a
    /// diagnosis, a line's end or nearest point in the gap
    /// ([`ConvexLine`]), a conic's middle, highest or lowest point over a plane
    /// ([`at_the_crests`]), or the first gap reading on the widest level of
    /// pieces that has one, even where the budget then ran out before the
    /// run was read out: so a trim refusal on such a run reads as in the
    /// band, and over a box the gap met may be only an enclosure's width. With none, the
    /// budget spent with no point read in the gap, a line with no nearest
    /// point whose bounds each fall past the band, which is no point read
    /// off, or a surface with no distance here (a spindle's sheet, a
    /// spline).
    Undecided(Option<geom_core::Indeterminate>),
}

/// **[`Between`] for the run of `carrier` between two parameters**, the
/// first where the reader has the carrier on the surface ([`Run`]'s
/// root), held there or read there within the band (`on`). The run's two ends are read first (`EndRunRead::At`), and
/// an end decided off answers `Leaves`, whichever way the run is given.
/// Else what lies between them answers ([`between_ends`]), and of a conic or
/// a spline on a cone by the reach over the run ([`reach_over`]). So `Stays` is a certificate, and
/// `Leaves` rests on a point read, never on what a probe steps over. A
/// line's certificate rests on its root as held: a root in the band's gap,
/// as one enclosed widely reads, is neither off nor open there.
///
/// An end rule's reading ([`run_reading`]) is not this one. It reads the
/// run's ends as one question, which a held root's gap would leave open,
/// so of a line it reads the end alone.
///
/// The reading is one question on the record, its ends' readings among it
/// ([`recorded_run`]): a definite answer stands there alone, and all that an
/// `Undecided` one read stands on the node.
pub(super) fn between<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (root, end): (T, T),
    on: Root,
    band: Band,
) -> Between {
    let run = Run { root, end };
    let dist = |q| height(surface, q);
    let walk = || {
        let read = |t| dist(carrier.eval(t)).map(|at| run_point(at.least, band));
        // Both ends are read, so the record is alike from either end.
        let ends = [read(root), read(end)];
        let off = |read: &Option<_>| matches!(read, Some(Ok(Sign::Positive | Sign::Negative)));
        if ends.iter().any(off) {
            return Between::Leaves;
        }
        let [_, at_end] = ends;
        let open = at_end.and_then(Result::err);
        let line = ConvexLine::of(surface, carrier);
        let pieces = || {
            let rho = reach_over(surface, carrier, (root, end), band);
            let most = Allowed::fixed(RUN_BUDGET).limit();
            walk_within(dist, rho, carrier, run, most, band)
        };
        between_ends(line, (run, on), pieces, open, band)
    };
    recorded_run(walk)
}

/// [`foot`]'s reading, and a spheroid's, whose distance is read
/// from above by its distance to one of its points
/// ([`geom::cover::beside_spheroid`]): a point read on is on, and one read
/// off is, the two parting by a thirtieth beside the surface.
fn height<T: Decide>(surface: &geom::Surface<T>, q: Point3<T>) -> Option<Nearest<T>> {
    if let geom::Surface::Spheroid { frame, radii } = *surface {
        return Some(Nearest::at(geom::cover::beside_spheroid(frame, radii, q)));
    }
    foot(surface, q)
}

/// **What the surface has nearest `q`** ([`Nearest`]): [`distance`]'s, and a
/// cone's, whose implicit residual is its elevation, the distance itself
/// ([`crate::cone_elevation`]). A cone's foot is on the nappe the point is
/// nearer, whichever a face holds. An elliptic cylinder's is found and not
/// solved for ([`crate::elliptic_wall::nearest`]), so past the depth it is found
/// to its lengths are two bounds, and [`distance`] has none. `None` on a
/// spheroid, a spindle's sheet and a spline.
pub fn foot<T: Decide>(surface: &geom::Surface<T>, q: Point3<T>) -> Option<Nearest<T>> {
    distance(surface, q)
        .map(Nearest::at)
        .or_else(|| {
            (surface.kind() == geom::SurfaceKind::Cone).then(|| {
                let dist = crate::implicit_residual(surface, q);
                let normal = crate::implicit_gradient(surface, q);
                Nearest::at((dist, q - normal * dist, normal))
            })
        })
        .or_else(|| {
            crate::elliptic_wall::elliptic_section(surface)
                .map(|(frame, section)| crate::elliptic_wall::nearest(&frame, section, q))
        })
}

/// **A surface's reach over a run of `carrier`**: a length no greater than
/// the distance from the surface to its medial axis at the foot of any
/// point within the band of it along the run. A surface of one reach has
/// that ([`reach`]); a cone's shrinks to nothing at its apex, and is read
/// for the run ([`cone_reach`]). `None` where [`foot`] is.
pub fn reach_over<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Option<MedialDistance<T>> {
    reach(surface).or_else(|| cone_reach(surface, carrier, super::ascending(run), band))
}

/// **A length no greater than a cone's reach over a run of `carrier`**. At
/// slant `L` from the apex the medial axis stands `L·tan α` in along the
/// normal (the cone's axis) and `L·cot α` out (the plane through the apex
/// square to it). The lesser of the foot's distance from the axis,
/// `L·sin α`, and its height over that plane, `L·cos α`, is under both.
/// That lesser length changes by no more than the length moved, so it is
/// read at the run's middle, less the run's half length, and less the
/// band's escalation for a point's foot, which stands no farther off where
/// a piece is read. Where the run may reach the apex this is no positive
/// length, and no piece reads clear of the medial axis.
fn cone_reach<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Option<MedialDistance<T>> {
    let cone = surface.cone()?;
    let speed = geom::carrier_speed::speed_sup_between(carrier, run.0, run.1);
    let from_apex = carrier.eval(geom::mid_param(run.0, run.1)) - cone.apex();
    let off_axis = from_apex.cross(cone.axis()).norm();
    let up = from_apex.dot(cone.axis()).abs();
    Some(MedialDistance::Bounded(
        off_axis.min(up) - geom_core::bisect::reach(speed, run) - band.escalate_width().at::<T>(),
    ))
}

/// Bounds on the carrier's speed over the piece `(a, b)`, the least no
/// less than zero: [`geom::carrier_speed::speed_inf_between`]'s and
/// [`geom::carrier_speed::speed_sup_between`]'s, which on a spline are its whole span's, each held to its speed at the middle and
/// the most that changes over half the piece where that is closer.
pub(crate) fn speeds_over<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> (T, T) {
    let floor = geom::carrier_speed::speed_inf_between(carrier, a, b);
    let top = geom::carrier_speed::speed_sup_between(carrier, a, b);
    let (floor, top) = (floor.get().max(T::zero()), top.get());
    let here = carrier.deriv(geom::mid_param(a, b)).norm();
    let away = (b - a).abs() * T::from_f64(0.5);
    let change = geom::carrier_speed::accel_hi_over(carrier, (a, b)) * away;
    // A crease bounds no rate, and the span's own are left.
    if geom_core::is_finite_length(change) {
        (floor.max(here - change), top.min(here + change))
    } else {
        (floor, top)
    }
}

/// The most metres a point of the piece `(a, b)` lies from its middle:
/// from any place in the middle's enclosure, to any in the ends'.
pub(crate) fn half_length<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> T {
    let mid = geom::mid_param(a, b);
    speeds_over(carrier, (a, b)).1 * (mid - a).abs().max((b - mid).abs())
}

/// A bound on the carrier's curvature over the piece `(a, b)`: the lesser
/// of [`geom::carrier_speed::curvature_hi_over`], which divides by the
/// carrier's least speed anywhere, and the piece's own, by its own least
/// speed ([`speeds_over`]). A conic's curvature is the product of its
/// semi-axes over its speed cubed.
pub(crate) fn bend_over<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> T {
    let slowest = speeds_over(carrier, (a, b)).0;
    let own = match carrier.conic() {
        Some(conic) => {
            let (u, v) = conic.semi_axes();
            u * v / slowest.powi(3)
        }
        None => geom::carrier_speed::accel_hi_over(carrier, (a, b)) / slowest.powi(2),
    };
    let whole = geom::carrier_speed::curvature_hi_over(carrier, (a, b));
    // Either alone holds, and a carrier's least speed may prove neither.
    match (
        geom_core::is_finite_length(own),
        geom_core::is_finite_length(whole),
    ) {
        (true, true) => own.min(whole),
        (true, false) => own,
        _ => whole,
    }
}

/// How far a stand-off ranging over `(lo, hi)` stands off `side`'s other
/// way, negative there: zero where the range lies on `side`.
pub(crate) fn off_the_other_way<T: Real>(side: NonzeroSign, (lo, hi): (T, T)) -> T {
    match side {
        NonzeroSign::Positive => lo,
        NonzeroSign::Negative => -hi,
    }
    .min(T::zero())
}

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is on `side` of `surface` or Zero**: none stands off it
/// the other way by more than the band's zero. The run is bisected, a
/// piece settling where it is proved to; what decides is one reading, of
/// the most the settled pieces reach the other way or of a point that
/// stands past the zero there (`name`, the caller's reading).
///
/// # Errors
///
/// [`DepartureRefusal::InBand`] where that reading is in the band.
/// [`DepartureRefusal::Unproved`] where a point stands clear the other
/// way, or the walk's budget proved nothing. [`DepartureRefusal::Unread`]
/// where a point has no distance.
pub(crate) fn one_sided_run<N: geom_core::Names, T: Decide<Value = T>>(
    name: N,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: NonzeroSign,
    band: Band,
) -> Result<(), DepartureRefusal<N::Escalation>> {
    let most = most_the_other_way(surface, carrier, run, side, band)?;
    let one_sided = decide(name, Margin::of(-most), band).map_err(DepartureRefusal::InBand)?;
    match one_sided {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(DepartureRefusal::Unproved),
    }
}

/// The most the run stands off the other way of `side`, as
/// [`one_sided_run`] decides it: over every piece where the bisection
/// proves each within the band's zero, else at the first piece's middle
/// found past it. It decides nothing.
///
/// # Errors
///
/// [`DepartureRefusal`], as [`one_sided_run`]'s where nothing was read.
fn most_the_other_way<E, T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: NonzeroSign,
    band: Band,
) -> Result<T, DepartureRefusal<E>> {
    most_over([surface], carrier, run, band, |[range]| {
        -off_the_other_way(side, range)
    })
}

/// The most the run stands off the curve two surfaces square to each other
/// meet in ([`walls`]), read as [`most_the_other_way`] reads: of the points
/// that stand off the first the other way of `side`, where one is given.
///
/// # Errors
///
/// [`most_the_other_way`]'s.
pub(crate) fn most_off_both<E, T: Decide<Value = T>>(
    walls: [&geom::Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: Option<NonzeroSign>,
    band: Band,
) -> Result<T, DepartureRefusal<E>> {
    most_over(walls, carrier, run, band, |[own, across]| {
        let a = match side {
            Some(side) => -off_the_other_way(side, own),
            None => own.0.abs().max(own.1.abs()),
        };
        if side.is_some() && at_least(T::zero(), a) {
            return T::zero();
        }
        let b = across.0.abs().max(across.1.abs());
        (a.powi(2) + b.powi(2)).sqrt()
    })
}

/// The most `far` makes of the run's stand-offs from `surfaces`, handed
/// each one's range over a piece, or its one value at a piece's middle:
/// over every piece where the bisection proves each at most the band's
/// zero, else at the first middle found past it.
fn most_over<E, T: Decide<Value = T>, const N: usize>(
    surfaces: [&geom::Surface<T>; N],
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
    far: impl Fn([(T, T); N]) -> T,
) -> Result<T, DepartureRefusal<E>> {
    let run = super::ascending(run);
    let zero = band.zero_width().at::<T>();
    let mut most = T::zero();
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        // A run's end may be known only to an enclosure, a window's is, and
        // a point read at a wide parameter is blurred: it is read at a
        // place in the middle, and `half_length` reaches the whole piece
        // from any place there.
        let Some((point, rate)) = mid.middle().map(|at| carrier.ders1_at(at)) else {
            return Step::Stop(Err(DepartureRefusal::Unread));
        };
        let ell = half_length(carrier, (a, b));
        let bend = bend_over(carrier, (a, b));
        let reads = surfaces.map(|surface| {
            let rho = reach(surface)?;
            let (dist, _, normal) = distance(surface, point)?;
            let curl = piece_curl(rho, bend, dist.abs(), ell, |axis_gap| {
                at_least(axis_gap, band.escalate_width().at::<T>())
            });
            let range = signed_range(
                dist,
                slope_along(UnitVec3::along(normal), UnitVec3::along(rate)),
                ell,
                curl,
            );
            Some((dist, range))
        });
        if reads.iter().any(Option::is_none) {
            return Step::Stop(Err(DepartureRefusal::Unread));
        }
        let none = (T::zero(), T::zero());
        let here = far(reads.map(|read| read.map_or(none, |(dist, _)| (dist, dist))));
        if !at_least(zero, here) {
            return Step::Stop(Ok(here));
        }
        let reaches = far(reads.map(|read| read.map_or(none, |(_, range)| range)));
        if at_least(zero, reaches) {
            most = most.max(reaches);
            Step::Settled
        } else {
            Step::Halve([(a, mid), (mid, b)])
        }
    };
    match bisect([run], piece) {
        Ok(None) => Ok(most),
        Ok(Some(stopped)) => stopped,
        Err(_) => Err(DepartureRefusal::Unproved),
    }
}

/// **Which side of a surface a span leaves one of its ends to**
/// ([`departure`]), by its distance from it ([`foot`]): along its normal, or
/// against it, or on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// Along the normal at the foot: the distance positive.
    Above,
    /// Against it.
    Below,
    /// Within the band of the surface from the end to the next meeting.
    On,
}

/// **The two questions a [`departure`] asks for its caller**, each under
/// a name of the caller's family, so that an undecided one is raised as
/// what the caller asks.
#[derive(Clone, Copy, Debug)]
pub struct DepartureNames<N> {
    /// Which side of the surface the span leaves to.
    pub side: N,
    /// How far the span stands off the other way before it stands clear.
    pub one_sided: N,
}

/// The names of a row that reads a departure's side, and not what decided
/// it: no caller's question.
#[cfg(test)]
pub(crate) const ANY_READING: DepartureNames<geom_core::test_support::StandIn> = DepartureNames {
    side: geom_core::test_support::StandIn::Reading,
    one_sided: geom_core::test_support::StandIn::Another,
};

/// Why [`departure`] read no side.
#[derive(Clone, Copy, Debug)]
pub enum DepartureRefusal<E> {
    /// The surface has no one [`reach`] here (a cone, a spline).
    Unread,
    /// The crossing reading refused: its leading window's why
    /// ([`super::CrossRefusal::leading`]).
    Cross(super::CrossWhy),
    /// A number the side rests on lies in the band: the stretch's middle,
    /// or the most the span stands off the other way before it, as the
    /// caller's family carries it.
    InBand(E),
    /// No number lies in the band and no side is proved: the stretch's
    /// middle is within the zero and the stretch is not certified on the
    /// surface, or the span is not shown to keep to one side before it.
    Unproved,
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
/// next meeting along the span (or the other end), or to the first window
/// the crossing reading placed nothing in; where that holds the end itself
/// the departure refuses. No meeting lies inside
/// it, so the side is that of any point of it decided off the surface
/// by its distance ([`foot`]; [`DepartureNames::side`]): its far end where that
/// is the span's end and no meeting, else its middle. A span the pose
/// reads lying on the surface leaves [`Leaves::On`], and so does a
/// stretch read within the band's zero where the run reading certifies
/// the whole of it on the surface.
///
/// **What stands between the end and the stretch is on the side answered
/// or Zero.** A joined run is decided on the surface throughout; a touch
/// or tangency window at the end, which the stretch starts past, is read
/// to stand off the other way by no more than the band's zero
/// ([`DepartureNames::one_sided`]), and the departure refuses where it
/// is not.
///
/// What an undecided side asks is the caller's: the side of a face, or of
/// a wall standing for one of its bounds.
///
/// **The record holds the side, under `names.side`, and not how it was read.** The
/// crossing reading goes over the whole span, and past the stretch a member
/// places a crossing where a box holds it in a window. The side rests on
/// neither: the stretch stops short of both, and no meeting lies in it at any
/// member. A side that rests on anything undecided leaves its whole reading. No
/// face is asked about here, and whether one holds the far crossing is a
/// question that this one neither asks nor answers.
///
/// # Errors
///
/// [`DepartureRefusal`].
pub fn departure<N: geom_core::Names, T: crate::ScalarLanes>(
    names: DepartureNames<N>,
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal<N::Escalation>> {
    departed(names, span, from, surface, band).map(|departed| match departed {
        Departed::Off { side, .. } => match side {
            NonzeroSign::Positive => Leaves::Above,
            NonzeroSign::Negative => Leaves::Below,
        },
        Departed::On => Leaves::On,
    })
}

/// What a departure rests on ([`departed`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Departed<V> {
    /// The span stands off the surface on `side` at the parameter `at`, it
    /// is on `side` all the way there from `start`, and before that no
    /// point stands off the other way past the band's zero.
    Off {
        /// The side, positive along the surface's normal.
        side: NonzeroSign,
        /// The parameter of the point decided off it.
        at: V,
        /// Where the stretch past the end's own meeting starts.
        start: V,
    },
    /// Within the band's zero of the surface from the end to the next
    /// meeting.
    On,
}

/// [`departure`], with what it rests on.
///
/// # Errors
///
/// [`DepartureRefusal`].
pub(crate) fn departed<N: geom_core::Names, T: crate::ScalarLanes>(
    names: DepartureNames<N>,
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Departed<T::Value>, DepartureRefusal<N::Escalation>> {
    if reach(surface).is_none() {
        return Err(DepartureRefusal::Unread);
    }
    let (read, side) = k_stats::step(
        "the side is one of the stretch up to the next meeting, and nothing past it is asked",
        || {
            let (read, undecided) =
                k_stats::rests_undecided(|| side_left(names, span, from, surface, band));
            let side = match &read {
                Ok(Departed::Off { side, .. }) => Some((*side).into()),
                Ok(Departed::On) => Some(Sign::Zero),
                Err(_) => None,
            };
            (read, side.filter(|_| !undecided))
        },
        |(_, side)| side.is_some(),
    );
    if let Some(side) = side {
        k_stats::answered(names.side, side);
    }
    read
}

/// [`departed`]'s reading.
fn side_left<N: geom_core::Names, T: crate::ScalarLanes>(
    names: DepartureNames<N>,
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Departed<T::Value>, DepartureRefusal<N::Escalation>> {
    use super::cross::Past;
    match super::cross::unrested(span, surface, band) {
        Ok(crossings) if matches!(crossings.pose, super::Pose::Lies(_)) => Ok(Departed::On),
        Ok(crossings) => {
            let none: &[core::convert::Infallible] = &[];
            match left_past(names, span, from, surface, crossings.meetings, none, band)? {
                Past::Short(left) => Ok(left),
                Past::Over { window, .. } => match window {},
            }
        }
        Err(refusal) => refusal.past(|meetings, windows| {
            left_past(names, span, from, surface, meetings, windows, band)
        }),
    }
}

/// [`left_past`]'s answer: a departure read short of every window or over one,
/// or why it was not read.
type LeftPast<N, T, W> = Result<
    super::cross::Past<Departed<<T as Real>::Value>, W>,
    DepartureRefusal<<N as geom_core::Names>::Escalation>,
>;

/// **[`departed`]'s answer**, off the meetings the crossing reading found and the
/// `windows` it could not read, none where it answered. The meetings are exact
/// outside the windows: the stretch is read up to the nearest window, and
/// refused only where the end's own meeting is not among them.
fn left_past<N, T, W>(
    names: DepartureNames<N>,
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    meetings: Vec<super::Meeting<T>>,
    windows: &[W],
    band: Band,
) -> LeftPast<N, T, W>
where
    N: geom_core::Names,
    T: crate::ScalarLanes,
    W: super::cross::Unread<T>,
{
    use super::OnSpan;
    use super::cross::Past;
    use crate::curve_pair::SpanEnd;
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
                // A touch stands for its whole arc within the band.
                OnSpan::Inside => match m.kind {
                    super::MeetingKind::Touch { arc } => {
                        (arc.0.without_tangent(), arc.1.without_tangent())
                    }
                    super::MeetingKind::Cross => (m.place.value(), m.place.value()),
                },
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
    // A closed edge's ends are one point, and its meeting there is held at one
    // of them: it is the other's too. The stretch starts at the end itself, and
    // the meeting still bounds it, a turn on.
    let at_the_seam = !held.iter().any(|&(_, _, own)| own)
        && meetings.iter().any(|m| m.on_span.end().is_some())
        && {
            let point = |t| span.carrier().value_view().eval(t);
            // An open ring counts as one, and is told to nobody here: its distance
            // stands on the record, and the corners that ask this side
            // (`topo::boolean::sectors`) keep that record whole.
            crate::curve_pair::ringed_by([point(other)], point(end), band)
                != crate::curve_pair::Ringed::Out
        };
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
    // The side past them is the same whichever the window holds, but a member
    // that tells its roots apart reads its first stretch inside it: the answer
    // rests on the window stepped over ([`super::cross::Unrested::past`]).
    let mut over = None;
    let mut start = start;
    let own = at_the_seam || held.iter().any(|&(_, _, own)| own);
    if !own && let Some(first) = windows.first() {
        // A fault is read past by no reader.
        if let Some(fault) = windows
            .iter()
            .map(W::window)
            .find(|w| w.why.fault().is_some())
        {
            return Err(DepartureRefusal::Cross(fault.why));
        }
        // Read along the span and not by the points: a curve that comes back past
        // its own vertex has points beside this end that are not at it. A closed
        // edge's window at its other end alone is not at this one either: `cross`
        // holds each window to the span with its near side the band's escalation
        // or more from the far end (`held_to`).
        let fastest = geom_core::SupSpeed::new(span.speed_sup().get().without_tangent());
        let at_end = windows.iter().position(|w| {
            let (lo, hi) = w.window().window;
            let near = if forward { lo } else { hi }.without_tangent();
            let along = if forward { near - end } else { end - near };
            let test = one_sided(
                WallRead::WindowAtEnd,
                Margin::metered_sup(along, fastest),
                band,
                "a proof: a window not shown at the end holds no start, and where none is the departure refuses",
            );
            let shown = test.prunes(SizedPass::NonPositive).is_some();
            // The refusal rests on a window not shown, and the start on the
            // one that is.
            let _on_record = test.rests();
            shown
        });
        let Some(k) = at_end else {
            return Err(DepartureRefusal::Cross(first.window().why));
        };
        // Only the window at the end says what may hold the end's meeting.
        let touch = matches!(
            windows[k].window().why,
            super::CrossWhy::Method {
                fault: MeetFault::Touch(_)
                    | MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                ..
            }
        );
        if !touch {
            return Err(DepartureRefusal::Cross(windows[k].window().why));
        }
        let (lo, hi) = windows[k].window().window;
        over = Some(k);
        start = if forward { hi } else { lo }.without_tangent();
    }
    // Whether a meeting, or a window past it, holds the stretch's start.
    let met = own || !windows.is_empty();
    let next = held
        .iter()
        .filter(|(_, _, own)| !*own)
        .map(|&(near, _, _)| near)
        .next();
    let ahead = || {
        let ahead = windows.iter().enumerate();
        ahead
            .filter(|&(k, _)| over != Some(k))
            .map(|(_, w)| w.window())
    };
    let ends_free = next.is_none() && ahead().next().is_none();
    let nearer = |a: T::Value, b: T::Value| if forward { a.min(b) } else { a.max(b) };
    let stop = ahead()
        .map(|w| {
            let (lo, hi) = (w.window.0.without_tangent(), w.window.1.without_tangent());
            if forward { lo } else { hi }
        })
        .fold(next.unwrap_or(other), nearer);
    let (carrier, on) = (span.carrier().value_view(), surface.value_view());
    // A window over the start leaves no stretch, and nothing read past it.
    if let Some(why) = over
        .map_or_else(|| ahead().next(), |k| Some(windows[k].window()))
        .map(|w| w.why)
        && (if forward {
            at_least(start, stop)
        } else {
            at_least(stop, start)
        })
    {
        return Err(DepartureRefusal::Cross(why));
    }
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
    let past = |answer, side| {
        Ok(match over {
            None => Past::Short(answer),
            Some(k) => Past::Over {
                answer,
                window: windows[k],
                to: side,
            },
        })
    };
    let mut in_band = None;
    for t in samples {
        let Some(at) = foot(&on, carrier.eval(t)) else {
            return Err(DepartureRefusal::Unread);
        };
        match decide(names.side, Margin::of(at.least), band) {
            Ok(sign @ (Sign::Positive | Sign::Negative)) => {
                let side = if sign == Sign::Positive {
                    NonzeroSign::Positive
                } else {
                    NonzeroSign::Negative
                };
                if over.is_some() {
                    // question-mark: not-a-search — the side is answered here
                    // or refused; no later sample is read after it.
                    one_sided_run(names.one_sided, &on, &carrier, (end, start), side, band)?;
                }
                return past(Departed::Off { side, at: t, start }, Some(sign));
            }
            Ok(Sign::Zero) => {}
            Err(why) => in_band = in_band.or(Some(why)),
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
        return past(Departed::On, None);
    }
    Err(in_band.map_or(DepartureRefusal::Unproved, DepartureRefusal::InBand))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod run_on_curve_rows {
    use super::{Run, run_on_curve};
    use geom::Curve3;
    use geom_core::{Band, Interval, Point3, Size, Tol, UnitVec3, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Whether the `x` axis from `end` to `root` metres along is read on a
    /// line that it crosses at `at`, at the angle `phi`.
    fn line_on_line<T: crate::ScalarLanes>(phi: f64, at: f64, root: f64, end: f64) -> bool {
        let f = T::from_f64;
        let point = |x: f64| Point3::new(f(x), f(0.0), f(0.0));
        let own = Curve3::line(point(0.0), UnitVec3::along(Vec3::unit_x()));
        let along = Vec3::new(f(phi.cos()), f(phi.sin()), f(0.0));
        let other = Curve3::line(point(at), UnitVec3::along(along));
        let run = Run {
            root: f(root),
            end: f(end),
        };
        run_on_curve(&own, run, &other, band())
    }

    /// **A line's run is on a line where both its ends are, however small the
    /// angle and however long the run.** A run past the crossing on both sides
    /// is on it to `ε/2` at each end; with its root alone off by `20ε`, or its
    /// end alone, it is not. Red where one end speaks for both, and where the
    /// sine of the two lines' angle is asked for a length.
    #[test]
    fn a_lines_run_on_a_line_is_read_at_both_ends() {
        let eps = band().zero();
        for long in [1.0, 30.0, 300.0] {
            // The angle that puts `long / 2` off by half a zero.
            let phi = eps / long;
            let far = 20.0 * long;
            let read = |root: f64, end: f64| {
                let read = line_on_line::<f64>(phi, 0.0, root, end);
                assert_eq!(read, line_on_line::<Interval>(phi, 0.0, root, end));
                read
            };
            let half = 0.5 * long;
            assert!(read(half, -half), "both ends on, {long} m");
            assert!(!read(far, half), "the root off, {long} m");
            assert!(!read(half, far), "the end off, {long} m");
        }
    }

    /// **A conic that goes nowhere along a line names no plane with it, and one
    /// that leans on it does**: a circle whose run touches the line, its plane
    /// square to the line, and turned to hold it. Red where a run is certified
    /// on a plane that nothing names.
    #[test]
    fn a_conics_run_is_read_on_a_line_that_its_plane_leans_on() {
        let line = Curve3::line(Point3::origin(), UnitVec3::along(Vec3::unit_x()));
        for r in [1e-2, 1.0, 100.0] {
            let half = 0.4 * (band().zero() / r).sqrt();
            let run = Run {
                root: half,
                end: -half,
            };
            let read = |axis: Vec3<f64>| {
                let centre = Point3::new(0.0, r, 0.0);
                let circle = Curve3::circle(centre, axis, Size::fixture(r), -Vec3::unit_y());
                run_on_curve(&circle, run, &line, band())
            };
            assert!(read(Vec3::unit_z()), "along the line, radius {r}");
            assert!(!read(Vec3::unit_x()), "square to it, radius {r}");
        }
    }
}

/// **The window at the end says whether it may be stepped over, and no other**
/// ([`left_past`]): an end in the band's gap, on a span that also holds a touch.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod end_window_rows {
    use super::{ANY_READING, Departed, DepartureRefusal, NonzeroSign, left_past};
    use crate::curve_face::{CrossWhy, Door, Undecided};
    use crate::curve_pair::{MeetFault, Span, SpanEnd};
    use crate::roots::Unsettled;
    use geom::{Curve3, Surface};
    use geom_core::{Band, Margin, Point3, Tol, Vec3};

    /// Red where the first window's reason is read for the end's: the touch would
    /// have the end's window stepped over, and a side read past it.
    #[test]
    fn a_touch_elsewhere_steps_over_no_end_in_the_gap() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let line = Curve3::line(
            Point3::new(0.0, 2.0, 0.0),
            geom::stated_direction(Vec3::unit_x()),
        );
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let row = geom_core::test_support::StandIn::Reading;
        let diag = geom_core::k_stats::decide(row, Margin::of(5e-9), band)
            .map_err(geom_core::Escalation::erased)
            .unwrap_err();
        let door = Door::ConicQuadric;
        let windows = [
            Undecided {
                window: (0.4, 0.5),
                why: CrossWhy::Method {
                    door,
                    fault: MeetFault::Unsettled(Unsettled::Tangency),
                },
            },
            Undecided {
                window: (1.0 - 1e-6, 1.0),
                why: CrossWhy::End {
                    door,
                    end: SpanEnd::Stop,
                    diag,
                },
            },
        ];
        let span = Span::new(&line, (0.0, 1.0));
        let read = |windows: &[_]| {
            left_past(
                ANY_READING,
                &span,
                SpanEnd::Stop,
                &wall,
                Vec::new(),
                windows,
                band,
            )
        };
        assert!(matches!(
            read(&windows),
            Err(DepartureRefusal::Cross(CrossWhy::End { .. }))
        ));
        // The touch at the end itself is stepped over.
        let mut at_the_end = windows[0];
        at_the_end.window = windows[1].window;
        assert!(read(&[at_the_end]).is_ok());
    }

    /// **A closed edge's meeting is its vertex's from the end that does not hold
    /// it, a window elsewhere on it or not.** The whole turn of a circle from one
    /// of its two crossings of a wall, and a stretch of it unread. Red where the
    /// far end is taken to have no meeting, and is refused on that stretch.
    #[test]
    fn a_closed_edges_far_end_is_met_beside_a_window() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = Curve3::circle(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        // It crosses at `±2π/3`, and is inside the wall between them about `π`.
        let from = 2.0 * core::f64::consts::FRAC_PI_3;
        let span = Span::new(&circle, (from, from + core::f64::consts::TAU));
        let found = crate::curve_face::cross(&span, &wall, band).unwrap();
        assert_eq!(found.meetings.len(), 2);
        let window = Undecided {
            window: (from + 4.0, from + 4.1),
            why: CrossWhy::Method {
                door: Door::ConicQuadric,
                fault: MeetFault::Unsettled(Unsettled::Tangency),
            },
        };
        for (end, side) in [
            (SpanEnd::Start, NonzeroSign::Negative),
            (SpanEnd::Stop, NonzeroSign::Positive),
        ] {
            let read = left_past(
                ANY_READING,
                &span,
                end,
                &wall,
                found.meetings.clone(),
                &[window],
                band,
            );
            let Ok(super::super::cross::Past::Short(got)) = read else {
                unreachable!("{end:?} is met, and stops short of the window");
            };
            assert!(
                matches!(got, Departed::Off { side: read, .. } if read == side),
                "from {end:?}: {got:?}"
            );
        }
    }

    /// **A window beside an end's point is not at the end unless it is there along
    /// the span.** Two spans that come back to their start: a circle's whole turn,
    /// with a touch at the far end alone, and a loop of a spline that passes
    /// through its own start, with a touch where it does. Red where a window is
    /// placed by its point: the stretch would start past it, on another side of
    /// the vertex.
    #[test]
    fn a_window_beside_the_ends_point_is_not_the_ends() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let circle = Curve3::circle(
            Point3::new(3.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        // Straight pieces from `(3, 0)` round a triangle and through it again.
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0], 1).unwrap();
        let points = [[3.0, 0.0], [4.0, 0.0], [4.0, 1.0], [3.0, 0.0], [2.0, 0.0]];
        let net = geom::NurbsCurve3::new(
            Knots::from(knots),
            points.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec(),
            vec![1.0; 5],
        );
        let spline = Curve3::Nurbs(std::sync::Arc::new(net.unwrap()));
        let turn = core::f64::consts::TAU;
        for (curve, stop, again) in [
            (&circle, turn, (turn - 1e-10, turn)),
            (&spline, 4.0, (3.0, 3.1)),
        ] {
            let span = Span::new(curve, (0.0, stop));
            let gap = curve.eval(again.0) - curve.eval(0.0);
            assert!(gap.norm() < band.zero(), "it comes back to its start");
            let read = |window| {
                let window = Undecided {
                    window,
                    why: CrossWhy::Method {
                        door: Door::ConicQuadric,
                        fault: MeetFault::Unsettled(Unsettled::Tangency),
                    },
                };
                left_past(
                    ANY_READING,
                    &span,
                    SpanEnd::Start,
                    &wall,
                    Vec::new(),
                    &[window],
                    band,
                )
            };
            assert!(matches!(read(again), Err(DepartureRefusal::Cross(_))));
            assert!(read((0.0, 0.1)).is_ok(), "one at the start is stepped over");
        }
    }
}

/// **A run's piece that is halved is no judged sample** ([`search_step`]),
/// and a run given up on one in the band's gap is judged on it.
#[cfg(all(test, feature = "probe"))]
#[allow(clippy::unwrap_used)]
mod step_rows {
    use super::{Between, EndRunRead, MedialDistance, Nearest, walk_pieces};
    use geom_core::decision::Decision as _;
    use geom_core::k_stats::{Probe, SampleOutcome, start_recording, take_samples};
    use geom_core::{Band, Point3, Real as _, Sign, Vec3};

    /// A run whose pieces reach as far from the surface as they are long, read
    /// at `6`, `3`, `1.5` and `0.75` zeros. Red where the halved ones are
    /// judged, where the last ones are not, or where the walk that one piece
    /// ends leaves its reading set aside.
    #[test]
    fn a_runs_halvings_are_not_shown_and_a_run_given_up_is_judged() {
        let zero = 1e-9;
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let p = Probe::from_f64;
        let x = Vec3::new(p(1.0), p(0.0), p(0.0));
        let line = geom::Curve3::line(
            Point3::new(p(0.0), p(0.0), p(0.0)),
            geom_core::UnitVec3::along(x),
        );
        let read = |zeros, most| {
            start_recording();
            let run = (p(0.0), p(zeros * zero));
            let on = |q| Some(Nearest::at((p(0.0), q, x)));
            let got = walk_pieces(on, MedialDistance::Unbounded, &line, run, most, band);
            let outcomes: Vec<_> = take_samples()
                .into_iter()
                .filter(|s| EndRunRead::of(s.predicate) == Some(EndRunRead::Run))
                .map(|s| s.outcome)
                .collect();
            (got, outcomes)
        };
        let (got, outcomes) = read(12.0, 64);
        assert!(matches!(got, Between::Stays));
        let halved = [SampleOutcome::NotShown; 7];
        let settled = [SampleOutcome::Definite(Sign::Zero); 8];
        assert_eq!(outcomes, [&halved[..], &settled[..]].concat());
        let (got, outcomes) = read(12.0, 1);
        assert!(matches!(got, Between::Undecided(None)));
        assert_eq!(outcomes, [SampleOutcome::Indeterminate]);
        // One piece at a hundred zeros, and nothing in the gap.
        let (got, outcomes) = read(200.0, 1);
        assert!(matches!(got, Between::Undecided(None)));
        assert_eq!(outcomes, [SampleOutcome::Definite(Sign::Positive)]);
    }
}
