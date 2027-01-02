//! Outerness as an **interpretation act** (M7-2 Leg B), with its rule
//! stated and its ambiguity refused.
//!
//! # Why there is anything to infer
//!
//! The kernel's own writer marks a face's outer bound
//! `FACE_OUTER_BOUND` and its rings `FACE_BOUND`, so import reads the
//! answer. FreeCAD 1.1.2 never writes `FACE_OUTER_BOUND` at all (0
//! occurrences in the 13 measured files): a face's rings are
//! syntactically indistinguishable, and which one is outer is
//! **geometry**, not syntax. That measurement is this lane's whole
//! reason to exist, so it is re-read from the committed corpus on every
//! test run rather than kept as a dated observation (issue #667's Q6):
//! `tests/freecad.rs`'s `the_committed_freecad_corpus_still_says_what_chart_and_units_quote`
//! reads the committed corpus and goes red if the count moves or the
//! marker appears.
//!
//! # The rule
//!
//! - A face with a **single** bound: that bound is outer *by
//!   definition* — there is nothing for it to be inside of. (Stated,
//!   because it is a definition and not a measurement.)
//! - A face with several bounds: each ring is mapped into the face
//!   surface's own (u, v) chart by the kernel's chart reading
//!   ([`uv_of`], at the file's band: `geom::Surface::chart_point`, and on
//!   a spline wall its feet, `geom_brep::FittedLane::chart_foot`),
//!   sampled into a chart polygon ([`image`]). The **outer** ring is the
//!   one whose polygon contains every other ring's, a ring read at each
//!   whole period where the chart has one; the signed
//!   (shoelace) area supplies the independent orientation signal, and
//!   the outer ring's sign must OPPOSE every inner ring's — a genuine
//!   hole reverses. Both signals must agree.
//! - Where a cone's chart leaves the question open, since a bound runs
//!   through the apex, which has no azimuth, or so near it that the
//!   azimuth turns faster than the bound is sampled, the same rule is
//!   read on the nappe seen along its axis ([`outer_along_the_axis`]),
//!   where the apex is a point like any other.
//! - A ring that winds a periodic chart has no polygon to contain
//!   anything. What such a ring bounds is the face reader's to say
//!   (`entities`' curved-face arm), which reads its winding here.
//!
//! # What refuses (D7: ambiguity is typed, never a guess)
//!
//! - **Seam dependence**: a ring that winds a periodic chart (a hole
//!   encircling the axis) has a chart image that depends on where the
//!   seam was cut. No containment answer read there is a fact about the
//!   surface, so it refuses. A ring that only straddles the seam does
//!   not wind, and reads whole on one lift.
//! - **Undecidability at the file's band**: a test point whose distance
//!   from a candidate polygon's boundary, carried out of the chart into
//!   metres by the local metric (`|∂S/∂u|`, `|∂S/∂v|`), does not read
//!   apart at the file's band.
//! - **No unique answer**: zero, or more than one, ring containing all
//!   the others.
//!
//! Where `FACE_OUTER_BOUND` IS present (the kernel's own dialect) it is
//! honored AND cross-checked against this inference; disagreement is a
//! typed error, not a preference (`entities`' face reader).

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::interval::min_bound;
use geom_core::period::Period;
use geom_core::predicate::Band;

use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use geom_core::{Point2, Point3};

/// Why an outerness inference could not answer (module docs). Carries
/// no entity ids — the caller names the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OuternessRefusal {
    /// The bound at this index stands off its spline wall, by this much in
    /// metres where one of its samples is.
    OffWall(usize, f64),
    /// A bound passes through a pole or an apex of a surface of closed form,
    /// or through a pole of a spline wall that closes on itself round it: the
    /// chart has no one place there, and which way round the bound goes is
    /// not read.
    ThroughPole,
    /// A sample of a bound has no one place on the spline wall read: the wall
    /// passes it twice, or a foot there was not settled.
    NotOnePlace,
    /// A ring's chart image is seam-dependent (module docs).
    SeamDependent,
    /// A containment test read in the file's band: the probe's distance
    /// from the candidate's boundary, in metres.
    UndecidableAtEps(f64),
    /// A containment test read Zero: one bound touches another at the
    /// file's band, the probe's distance from the candidate's boundary in
    /// metres.
    RingsTouch(f64),
    /// No ring, or more than one, contains all the others.
    NoUniqueOuter,
    /// Whether one ring holds another, or which way one turns, rests on what
    /// a boundary does between two samples of it.
    BetweenSamples,
    /// A ring turns the same way as the bound that holds it, or no bound
    /// turns against all the rest on a surface where one must: a hole
    /// reverses.
    OrientationContradicts,
    /// No bound of a torus face is its outer one by the way they turn: every
    /// one turns one way, or the only one turns as a hole does. The face
    /// outside them all goes round the torus both ways.
    RoundTheTorus,
    /// The surface is neither one of closed form nor a spline, so no
    /// reader inverts its chart.
    UnsupportedChart,
}

impl OuternessRefusal {
    /// Whether the geometry decided against every bound as the outer one,
    /// so that no statement of the file makes one of them outer. Every
    /// other refusal is a reading not taken, which a statement answers. A
    /// sphere's bounds are not asked this: any of them may be outer
    /// ([`infer_outer`]).
    pub(crate) fn decided(self) -> bool {
        match self {
            Self::NoUniqueOuter | Self::OrientationContradicts | Self::RoundTheTorus => true,
            Self::OffWall(..)
            | Self::ThroughPole
            | Self::NotOnePlace
            | Self::SeamDependent
            | Self::UndecidableAtEps(_)
            | Self::RingsTouch(_)
            | Self::BetweenSamples
            | Self::UnsupportedChart => false,
        }
    }

    /// **The import door's error for this refusal at face `id`**, whose
    /// bounds are the records `bounds`: a bound off its wall is that bound's
    /// miss, a
    /// containment distance that does not read apart is an interpretation
    /// refusal at the file band `file` (touching where it reads Zero, in
    /// band where it does not decide; either way only the levers that
    /// read the rings apart are offered, since this act needs them
    /// apart), and every other refusal a typed topology defect.
    pub(crate) fn refused(self, id: u64, bounds: &[u64], file: FileBand) -> crate::StepImportError {
        let what = match self {
            Self::OffWall(bound, off) => {
                let id = bounds.get(bound).copied().unwrap_or(id);
                match file.agree_at(id, Reading::BoundOnWall, off) {
                    Err(miss) => return miss,
                    Ok(()) => return Self::NotOnePlace.refused(id, bounds, file),
                }
            }
            Self::RingsTouch(gap) => {
                return file.refused(id, file.touching(Reading::RingContainment, gap));
            }
            Self::UndecidableAtEps(gap) => {
                return file.refused(id, file.apart_in_band(Reading::RingContainment, gap));
            }
            Self::ThroughPole => {
                "a face with several bounds, one of which passes through a pole or an apex \
                 of its surface, where the surface's parameters name no one place: which \
                 bound holds the others is not read. Recourse: state one bound as the \
                 FACE_OUTER_BOUND"
            }
            Self::NotOnePlace => {
                "a face with several bounds, a point of one of which has no one place on \
                 the face's spline surface that the import reads (the surface passes it \
                 twice, or nearly does): which bound holds the others is not read. \
                 Recourse: state one bound as the FACE_OUTER_BOUND"
            }
            Self::SeamDependent => {
                "a face bound whose chart image depends on where the periodic seam was \
                 cut (a ring wrapping the surface's period): the containment answer \
                 would be an artifact of the seam, not a fact about the surface"
            }
            Self::NoUniqueOuter => {
                "a face with no single bound containing all the others — the STEP \
                 outer/inner reading has no unique answer here"
            }
            Self::BetweenSamples => {
                "a face with two bounds so near each other, or one that turns so much \
                 between two of the points the import samples it at, that the points do \
                 not say which bound holds which. Recourse: state one bound as the \
                 FACE_OUTER_BOUND"
            }
            Self::OrientationContradicts => {
                "a face with a ring that turns the same way as the bound that would hold \
                 it, where a hole turns the other way: the file contradicts itself"
            }
            Self::RoundTheTorus => {
                "a torus face none of whose bounds is an outer one by the way they turn: \
                 either the file states it inside out, or it is the wall outside them all, \
                 which goes round the torus both ways and to which the import adds no seams \
                 (`work/importgate/step-import-refuses-curved-faces-whose-bounds-leave-no-seam.md`). \
                 Recourse: state the wall with its seam edges, in one bound that holds the \
                 rest"
            }
            Self::UnsupportedChart => {
                "a face on a surface whose chart no reader inverts, so \
                 outerness cannot be inferred (state FACE_OUTER_BOUND instead)"
            }
        };
        crate::StepImportError::Topology { id, what }
    }
}

/// The chart preimage of `p` on `surface`, read at the file's band
/// ([`crate::interpret::file_band`]) and kept only where it names one
/// point ([`placed`]). `None` where it names none, or there is no band.
pub(crate) fn uv_of(
    surface: &Surface<f64>,
    p: Point3<f64>,
    band: Option<Band>,
) -> Option<Point2<f64>> {
    match placed(surface, p, band?) {
        Ok(Place::At(uv)) => Some(uv),
        _ => None,
    }
}

/// Where a point of a surface stands in its chart.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// At one point.
    At(Point2<f64>),
    /// At a pole of a spline wall: anywhere along this side of the chart, all
    /// of which is the one point.
    Pole(geom_brep::ChartSide),
}

/// **The place of `p` in `surface`'s chart**, read at `band`: a spline wall's
/// pole or its one foot ([`one_foot`]), or geom's reading
/// ([`Surface::chart_point`]).
///
/// # Errors
///
/// [`OuternessRefusal::ThroughPole`] at a pole or an apex of a surface of
/// closed form, where every azimuth maps to one place;
/// [`OuternessRefusal::OffWall`] (its bound left at 0) and
/// [`OuternessRefusal::NotOnePlace`] on a spline wall; and
/// [`OuternessRefusal::UnsupportedChart`].
fn placed(surface: &Surface<f64>, p: Point3<f64>, band: Band) -> Result<Place, OuternessRefusal> {
    if let Surface::Nurbs(wall) = surface {
        return match pole_at(wall, p, band)? {
            Some(side) => Ok(Place::Pole(side)),
            None => one_foot(surface, wall, p, band).map(Place::At),
        };
    }
    let read = surface.chart_point(p, band);
    let read = read.map_err(|_| OuternessRefusal::UnsupportedChart)?;
    if !read.singular && read.uv.x.is_finite() && read.uv.y.is_finite() {
        Ok(Place::At(read.uv))
    } else {
        Err(OuternessRefusal::ThroughPole)
    }
}

/// The pole of the spline `wall` that `p` is, by the side of the chart it is.
///
/// # Errors
///
/// [`OuternessRefusal::NotOnePlace`] where the band does not say whether `p`
/// is one.
fn pole_at(
    wall: &geom::NurbsSurface<f64>,
    p: Point3<f64>,
    band: Band,
) -> Result<Option<geom_brep::ChartSide>, OuternessRefusal> {
    for (side, pole) in geom_brep::chart_singularity::collapsed_sides(wall) {
        let off = p.distance(pole);
        if off <= band.zero() {
            return Ok(Some(side));
        }
        if off < band.escalate() {
            return Err(OuternessRefusal::NotOnePlace);
        }
    }
    Ok(None)
}

/// **The one place of `surface`, the spline `wall`, at `p`**: its foot within the
/// band, of every foot there ([`geom_brep::FittedLane::chart_foot`], which
/// reads every sheet). Feet whole periods apart are one place, and so are
/// feet the wall runs no farther than the band between.
///
/// # Errors
///
/// [`OuternessRefusal::OffWall`] where the wall is off `p`, by the distance of
/// its nearest foot, and [`OuternessRefusal::NotOnePlace`] where it passes `p`
/// twice or a foot is not settled.
fn one_foot(
    surface: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    p: Point3<f64>,
    band: Band,
) -> Result<Point2<f64>, OuternessRefusal> {
    let periods = periods(surface, band);
    let feet = geom_brep::FittedLane::certified()
        .chart_foot(p, wall, band)
        .map_err(|_| OuternessRefusal::NotOnePlace)?;
    let Some((&first, rest)) = feet.split_first() else {
        let near = wall.project(p);
        return Err(match near.best {
            Some(foot) if near.nearest => OuternessRefusal::OffWall(0, foot.distance),
            _ => OuternessRefusal::NotOnePlace,
        });
    };
    let jet = surface.jet(first.x, first.y);
    let one = rest.iter().all(|&foot| {
        let off = near(periods, foot, first) - first;
        (jet.du * off.x + jet.dv * off.y).norm() <= band.escalate()
    });
    one.then_some(first).ok_or(OuternessRefusal::NotOnePlace)
}

/// A chart's period in each of `(u, v)`, none where it does not wrap.
pub(crate) type Periods = [Option<Period<f64>>; 2];

/// Where the chart wraps — where a wrapping ring image is seam-dependent
/// (module docs). A spline wall wraps by the width of its knot domain in
/// each channel its net closes in ([`geom_brep::spline_net_closes`]).
pub(crate) fn periods(surface: &Surface<f64>, band: Band) -> Periods {
    let turn = Some(Period::angle());
    match surface {
        Surface::Plane { .. } => [None, None],
        Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. } => [turn, None],
        Surface::Torus { .. } => [turn, turn],
        Surface::Nurbs(wall) => {
            let wraps = |channel, (lo, hi): (f64, f64)| {
                geom_brep::spline_net_closes(wall, channel, band).then(|| Period::of_domain(lo, hi))
            };
            [
                wraps(geom_brep::ChartAxis::U, wall.knot_values_u().domain()),
                wraps(geom_brep::ChartAxis::V, wall.knot_values_v().domain()),
            ]
        }
        // No reader inverts this chart ([`OuternessRefusal::UnsupportedChart`]),
        // so nothing is lifted in it.
        Surface::Approx(_) => [None, None],
    }
}

/// `uv` moved by whole periods to its copy nearest `to`.
fn near([per_u, per_v]: Periods, uv: Point2<f64>, to: Point2<f64>) -> Point2<f64> {
    let moved = |x: f64, to: f64, period: Option<Period<f64>>| period.map_or(x, |p| p.near(x, to));
    Point2::new(moved(uv.x, to.x, per_u), moved(uv.y, to.y, per_v))
}

/// The chart about one point drawn flat in the surface's own metric there: a
/// step's length on it is the length the surface gives the step, to first
/// order, whatever angle the chart's two directions make.
struct Flat {
    /// The images of a step in `u` and of one in `v`.
    axes: [Point2<f64>; 2],
}

impl Flat {
    fn at(surface: &Surface<f64>, p: Point2<f64>) -> Self {
        let jet = surface.jet(p.x, p.y);
        let run = jet.du.norm();
        // A direction of no speed (at a pole) leaves the other as it is.
        let along = if run > 0.0 {
            jet.dv.dot(jet.du) / run
        } else {
            0.0
        };
        let across = if run > 0.0 {
            jet.dv - jet.du * (along / run)
        } else {
            jet.dv
        };
        Self {
            axes: [Point2::new(run, 0.0), Point2::new(along, across.norm())],
        }
    }

    fn draw(&self, q: Point2<f64>) -> Point2<f64> {
        let [u, v] = self.axes;
        Point2::new(u.x * q.x + v.x * q.y, u.y * q.x + v.y * q.y)
    }

    /// The area on the surface of a unit of the chart's.
    fn area(&self) -> f64 {
        let [u, v] = self.axes;
        (u.x * v.y - u.y * v.x).abs()
    }
}

/// A closed ring's samples in traversal order, each with a length that the
/// boundary from it to the next is no longer than.
#[derive(Clone, Debug)]
pub(crate) struct Ring {
    pub(crate) points: Vec<Point3<f64>>,
    pub(crate) arcs: Vec<f64>,
}

impl Ring {
    /// Whether the boundary from sample `k` to the next stays by the straight
    /// side between them: it is no longer than √2 times that. Sixteen samples
    /// to a conic do, and a spline that doubles back between two does not.
    pub(crate) fn followed(chord: f64, arc: f64) -> bool {
        arc <= core::f64::consts::SQRT_2 * chord
    }

    fn side(&self, k: usize) -> f64 {
        let next = self.points[(k + 1) % self.points.len()];
        self.points[k].distance(next)
    }
}

/// One bound's chart image: its polygon, lifted continuously, and how
/// often it winds each period.
pub(crate) struct Image {
    /// The chart samples, in traversal order (unwrapped continuously in
    /// each periodic direction). At a pole there are two, one at either end
    /// of what the boundary crosses of the side that is the pole.
    poly: Vec<Point2<f64>>,
    /// For the side from each of them to the next, the length of the boundary
    /// there, where the side does not follow it ([`Ring::followed`]).
    loose: Vec<Option<f64>>,
    /// The whole periods its closed walk gains in `(u, v)`: `(0, 0)` for
    /// a ring that bounds a region of the chart.
    pub(crate) winding: (i32, i32),
}

/// The chart image of the closed ring `ring`.
///
/// # Errors
///
/// [`placed`]'s for a sample with no one preimage,
/// [`OuternessRefusal::SeamDependent`] for samples too sparse to unwrap.
pub(crate) fn image(
    surface: &Surface<f64>,
    ring: &Ring,
    band: Band,
) -> Result<Image, OuternessRefusal> {
    let periods = periods(surface, band);
    let n = ring.points.len();
    let places = ring.points.iter().map(|&p| placed(surface, p, band));
    let places = places.collect::<Result<Vec<_>, _>>()?;
    // The walk starts off a pole, so that a pole has a sample before it.
    let start = places.iter().position(|p| matches!(p, Place::At(_)));
    let start = start.ok_or(OuternessRefusal::NotOnePlace)?;
    let mut poly: Vec<Point2<f64>> = Vec::with_capacity(n);
    let mut loose = Vec::with_capacity(n);
    let lifted = |prev, uv| lifted(periods, prev, uv);
    let mut pole = None;
    for k in (0..n).map(|k| (start + k) % n) {
        let arc = ring.arcs[k];
        let arc = (!Ring::followed(ring.side(k), arc)).then_some(arc);
        match (places[k], poly.last().copied()) {
            (Place::At(uv), None) => poly.push(uv),
            (Place::At(uv), Some(prev)) => match pole.take() {
                None => poly.push(lifted(prev, uv)?),
                Some(side) => {
                    // The boundary leaves the pole at this sample's place on
                    // the side.
                    poly.push(at_pole(surface, side, uv));
                    loose.push(None);
                    poly.push(uv);
                }
            },
            (Place::Pole(side), Some(prev)) if pole.is_none() => {
                let wraps = match side.fixed {
                    geom_brep::ChartAxis::U => periods[1],
                    geom_brep::ChartAxis::V => periods[0],
                };
                if wraps.is_some() {
                    return Err(OuternessRefusal::ThroughPole);
                }
                poly.push(at_pole(surface, side, prev));
                pole = Some(side);
            }
            // Two samples at one pole: the first stands for both.
            (Place::Pole(_), _) => continue,
        }
        loose.push(arc);
    }
    let (Some(&first), Some(&last)) = (poly.first(), poly.last()) else {
        return Err(OuternessRefusal::NotOnePlace);
    };
    if let Some(side) = pole {
        poly.push(at_pole(surface, side, first));
        loose.push(None);
    }
    // The walk closed on its first sample: whole periods, up to sampling
    // arithmetic, in each periodic direction, and nothing in the others.
    let closed = lifted(last, first)?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a whole number no larger than the sample count"
    )]
    let turns = |d: f64, period: Option<Period<f64>>| {
        period.map_or(0, |period| (d / period.length()).round() as i32)
    };
    let winding = (
        turns(closed.x - first.x, periods[0]),
        turns(closed.y - first.y, periods[1]),
    );
    Ok(Image {
        poly,
        loose,
        winding,
    })
}

/// The point of `side`, a pole of the spline `surface`, across from `uv`.
fn at_pole(surface: &Surface<f64>, side: geom_brep::ChartSide, uv: Point2<f64>) -> Point2<f64> {
    use geom_brep::{ChartAxis, ChartEnd};
    let Surface::Nurbs(wall) = surface else {
        return uv;
    };
    let held = |(lo, hi): (f64, f64)| match side.end {
        ChartEnd::Low => lo,
        ChartEnd::High => hi,
    };
    match side.fixed {
        ChartAxis::U => Point2::new(held(wall.knot_values_u().domain()), uv.y),
        ChartAxis::V => Point2::new(uv.x, held(wall.knot_values_v().domain())),
    }
}

/// `uv` on the branch of each wrapping channel that is continuous with
/// `prev`.
fn lifted(
    periods: Periods,
    prev: Point2<f64>,
    uv: Point2<f64>,
) -> Result<Point2<f64>, OuternessRefusal> {
    let lifted = near(periods, uv, prev);
    followed(periods[0], prev.x, lifted.x)?;
    followed(periods[1], prev.y, lifted.y)?;
    Ok(lifted)
}

/// **The parameters that a walk of `carrier` over `(t0, t1)` stops at**,
/// ascending, both ends among them. A rational curve of degree `p` meets a
/// plane at most `p` times in a knot span, so it goes at most `p + 1` half
/// turns round any axis there, and the walk steps `8(p + 1)` times a span.
pub(crate) fn walk(carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> Vec<f64> {
    let (inner, degree): (Vec<f64>, usize) = match carrier {
        Curve3::Nurbs(net) => {
            let knots = net.knot_values();
            let inner = knots.breakpoints().filter(|&t| t0 < t && t < t1);
            (inner.collect(), knots.degree())
        }
        _ => (Vec::new(), 2),
    };
    let breaks: Vec<f64> = [t0].into_iter().chain(inner).chain([t1]).collect();
    let steps = u32::try_from(8 * (degree + 1)).unwrap_or(u32::MAX);
    let within = |span: &[f64]| {
        let (from, step) = (span[0], (span[1] - span[0]) / f64::from(steps));
        (0..steps).map(move |k| from + step * f64::from(k))
    };
    breaks.windows(2).flat_map(within).chain([t1]).collect()
}

/// **The chart samples of `carrier` over `(t0, t1)`, lifted in runs**, each
/// run continuous in every angle. A curve through a pole or an apex has no
/// azimuth there, and its runs are the stretches beside it.
///
/// Where a step of the [`walk`] is too long to lift it is halved, down to
/// `2⁻³⁰` of itself, which only a curve through a pole outlasts.
pub(crate) fn lifted_runs(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    trim: (f64, f64),
    band: Band,
) -> Vec<Vec<Point2<f64>>> {
    let periods = periods(surface, band);
    let mut runs: Vec<Vec<Point2<f64>>> = Vec::new();
    // The run being walked, and the parameter it has reached.
    let mut run: Vec<Point2<f64>> = Vec::new();
    let mut from = trim.0;
    for next in walk(carrier, trim) {
        let least = (next - from) * geom_core::pow2(-30);
        let mut ahead = vec![next];
        while let Some(&t) = ahead.last() {
            let read = uv_of(surface, carrier.eval(t), Some(band));
            let lift = read.map(|uv| run.last().map_or(Ok(uv), |&prev| lifted(periods, prev, uv)));
            match (lift, read) {
                (Some(Ok(uv)), _) => run.push(uv),
                (Some(Err(_)), _) if t - from > least => {
                    ahead.push(geom::mid_param(from, t));
                    continue;
                }
                (_, beyond) => {
                    runs.push(core::mem::take(&mut run));
                    run.extend(beyond);
                }
            }
            from = t;
            ahead.pop();
        }
    }
    runs.push(run);
    runs.retain(|run| !run.is_empty());
    runs
}

/// **A piece of a ring as it is met turning about an axis**: a ball that
/// holds it, by its centre's chart azimuth `at` and distance `rho` from the
/// axis and its radius, which is less than `rho`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Swept {
    at: f64,
    rho: f64,
    radius: f64,
}

impl Swept {
    /// Half the range of azimuths the ball takes up.
    fn half(self) -> f64 {
        geom_core::Real::asin(self.radius / self.rho)
    }

    /// How far the ball stands from the half-plane at azimuth `u`: negative
    /// where it reaches it. Bounds from below the piece's distance from any
    /// meridian or ruling there.
    fn clearance(self, u: f64) -> f64 {
        let off = (Period::<f64>::angle().near(u, self.at) - self.at).abs();
        let beside = if off < core::f64::consts::FRAC_PI_2 {
            self.rho * geom_core::Real::sin(off)
        } else {
            self.rho
        };
        beside - self.radius
    }
}

/// The widest half-range of azimuth a piece of a ring is left at, in
/// radians, where halving it further can narrow it: what a gap between
/// rings may lose at each side.
const SWEPT_HALF: f64 = 0.01;

/// How often an edge is halved for [`swept`]: past it a piece is as good as
/// it gets.
///
/// **Part of the construction, and no cap** (`docs/DESIGN.md` `[failure]`):
/// a piece left wider narrows the gaps between the rings, and so can move
/// the azimuth a chart's seam is laid at ([`clear_azimuth`]). A piece still
/// not shown clear of the axis there answers `None`, which refuses the face.
const SWEPT_DEPTH: u32 = 12;

/// **What the edge `carrier` over `span` sweeps about the axis of
/// `frame`**, in balls read off its covers
/// ([`Curve3::cover_over`]), so that every point of it is in one: halved
/// until each is narrow ([`SWEPT_HALF`]). `nappe` is the side of the apex a
/// cone's edge is on, whose azimuth on the negative one is the one opposite.
/// `None` where a ball reaches the axis however short the piece, or the
/// carrier has no cover.
pub(crate) fn swept(
    frame: geom::Frame<f64>,
    nappe: f64,
    (carrier, span): (&Curve3<f64>, (f64, f64)),
) -> Option<Vec<Swept>> {
    let axis = frame.axis();
    let mut out = Vec::new();
    let mut open = vec![(span, 0)];
    while let Some(((t0, t1), depth)) = open.pop() {
        let cover = carrier
            .cover_over(geom::cover::ParamWindow::new(t0, t1))
            .ok()?;
        let (centre, radius) = cover.ball();
        let off = centre - frame.origin();
        let across = off - axis * off.dot(axis);
        let rho = across.norm();
        let piece = Swept {
            at: frame.azimuth(frame.origin() + across * nappe).near(0.0),
            rho,
            radius,
        };
        let bounded = radius < rho;
        if bounded && (piece.half() <= SWEPT_HALF || depth == SWEPT_DEPTH) {
            out.push(piece);
        } else if depth < SWEPT_DEPTH {
            let mid = geom::mid_param(t0, t1);
            open.extend([((t0, mid), depth + 1), ((mid, t1), depth + 1)]);
        } else {
            return None;
        }
    }
    Some(out)
}

/// Why [`clear_azimuth`] names none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum NoClearAzimuth {
    /// The rings' ranges leave no azimuth between them.
    NoGap,
    /// The clearest azimuth between them comes within the file's band of a
    /// ring.
    Close(crate::interpret::Refusal),
}

/// An azimuth at which a meridian or a ruling reads apart from every one of
/// `rings` at the file's band: `preferred` where it does, or the clearest
/// of the middles of the gaps between them, in `[0, 2π)` (the first of
/// equals, from azimuth zero up).
///
/// # Errors
///
/// [`NoClearAzimuth`] where none does.
pub(crate) fn clear_azimuth(
    preferred: f64,
    rings: &[Swept],
    file: FileBand,
) -> Result<f64, NoClearAzimuth> {
    let period = Period::<f64>::angle();
    let turn = period.length();
    let clearance = |u: f64| {
        rings
            .iter()
            .map(|r| r.clearance(u))
            .fold(f64::INFINITY, min_bound)
    };
    let apart = |gap: f64| gap > 0.0 && file.read(Reading::SeamClearance, gap) == Read::Apart;
    if rings.is_empty() || apart(clearance(preferred)) {
        return Ok(preferred);
    }
    let mut arcs: Vec<(f64, f64)> = rings
        .iter()
        .map(|r| {
            let start = period.near(r.at - r.half(), 0.5 * turn);
            (start, start + 2.0 * r.half())
        })
        .collect();
    arcs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut reached = f64::NEG_INFINITY;
    let mut best: Option<(f64, f64)> = None;
    let around = arcs.iter().copied().chain([(arcs[0].0 + turn, 0.0)]);
    for (start, end) in around {
        if reached.is_finite() && start > reached {
            let u = period.near(geom::mid_param(reached, start), 0.5 * turn);
            let gap = clearance(u);
            if gap > 0.0 && best.is_none_or(|(widest, _)| gap > widest) {
                best = Some((gap, u));
            }
        }
        reached = reached.max(end);
    }
    let (gap, u) = best.ok_or(NoClearAzimuth::NoGap)?;
    match file.read(Reading::SeamClearance, gap) {
        Read::Apart => Ok(u),
        Read::Zero => Err(NoClearAzimuth::Close(
            file.touching(Reading::SeamClearance, gap),
        )),
        Read::InBand => Err(NoClearAzimuth::Close(
            file.apart_in_band(Reading::SeamClearance, gap),
        )),
    }
}

/// The bound [`infer_outer`] reads as the outer one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Inferred {
    pub(crate) outer: usize,
    /// For each bound, whether the reading proves that it is not the outer
    /// one. Where a containment was read nearer a boundary than it was
    /// sampled, only a bound that closes less than `outer` does is, whatever
    /// the samples leave out of either.
    pub(crate) ruled_out: Vec<bool>,
}

/// **A cone seen along its axis**: each of its points and curves as it stands
/// in the plane across the axis at the apex.
pub(crate) struct AlongTheAxis {
    apex: Point3<f64>,
    axis: geom_core::Vec3<f64>,
}

impl AlongTheAxis {
    /// Of `surface`, where it is a cone.
    pub(crate) fn of(surface: &Surface<f64>) -> Option<Self> {
        let Surface::Cone(cone) = surface else {
            return None;
        };
        Some(Self {
            apex: cone.apex(),
            axis: cone.axis(),
        })
    }

    /// How far `p` stands from the apex along the axis.
    fn height(&self, p: Point3<f64>) -> f64 {
        (p - self.apex).dot(self.axis)
    }

    /// `p` as it is seen.
    pub(crate) fn point(&self, p: Point3<f64>) -> Point3<f64> {
        p - self.axis * self.height(p)
    }
}

/// **Which of `rings` is the outer bound of a cone's face, read on the
/// cone seen along its axis**, in the plane across it at the apex. One
/// nappe, its apex with it, stands over that plane one point to a point,
/// so a bound holds there what it holds on the cone, and no length is
/// greater there than on it. The face is on one nappe and ends, so it is
/// what its outer bound holds.
///
/// A rim is an arc there, which the chart has straight, so a ring close by
/// one is read only as well as the rim is sampled. `rings` are best finer
/// than [`infer_outer`]'s, and are asked second.
///
/// `seen` is each of them as [`AlongTheAxis`] sees it, each side with the
/// length of what is seen: on a narrow cone that is a small share of the
/// boundary's own, and a bound on the boundary's says little of it.
///
/// **What it finds is the outer bound, and what it refuses is no finding
/// against a bound that the file states outer**: a refusal can be the
/// sampling's, whatever [`OuternessRefusal::decided`] says of it.
///
/// # Errors
///
/// [`infer_outer`]'s in that plane; [`OuternessRefusal::UnsupportedChart`] for
/// a surface that is no cone; [`OuternessRefusal::ThroughPole`] for a ring on
/// both nappes; [`OuternessRefusal::NoUniqueOuter`] for rings on different
/// nappes; and [`OuternessRefusal::SeamDependent`] for one that goes round
/// the axis inside another, or whose samples do not say that it does not: the
/// two may be a band's rims.
pub(crate) fn outer_along_the_axis(
    surface: &Surface<f64>,
    (rings, seen): (&[Ring], &[Ring]),
    file: FileBand,
) -> Result<Inferred, OuternessRefusal> {
    let (Surface::Cone(cone), Some(along)) = (surface, AlongTheAxis::of(surface)) else {
        return Err(OuternessRefusal::UnsupportedChart);
    };
    let band = file.band();
    let mut nappe = None;
    for ring in rings {
        let mut side = None;
        for &p in &ring.points {
            let read = surface.chart_point(p, band);
            let read = read.map_err(|_| OuternessRefusal::UnsupportedChart)?;
            let up = along.height(p);
            if !read.singular && *side.get_or_insert(up > 0.0) != (up > 0.0) {
                return Err(OuternessRefusal::ThroughPole);
            }
        }
        if let Some(side) = side
            && *nappe.get_or_insert(side) != side
        {
            return Err(OuternessRefusal::NoUniqueOuter);
        }
    }
    let plane = Surface::Plane {
        frame: cone.held_frame().with_origin(along.apex),
    };
    let read = infer_outer(&plane, seen, file)?;
    // A winding that does not read is taken as one: two samples over a quarter
    // turn apart have the apex within half the line between them.
    let winds =
        |ring: &Ring| !image(surface, ring, band).is_ok_and(|image| image.winding == (0, 0));
    if (0..rings.len()).any(|i| i != read.outer && winds(&rings[i])) {
        return Err(OuternessRefusal::SeamDependent);
    }
    Ok(read)
}

/// Which of `rings` is the outer bound (module docs' rule), each read into
/// the chart at the file's band, where each containment is decided.
///
/// **How the bounds turn is read first**: it is the whole polygon's, so it
/// stands where a containment is read between samples. Off a sphere only a
/// bound that turns against every other can hold them, and only such a one
/// is asked. Where there is none the bounds contradict, but for a torus's
/// that all turn one way: they may bound the one region outside them all.
///
/// On a sphere the answer is a choice and not a finding: every bound there
/// has a disc on each side, so any may be the outer one, and which holds
/// which in the chart follows the axis the sphere is placed on.
///
/// # Errors
///
/// [`OuternessRefusal`] — every ambiguity D7 forbids guessing through.
pub(crate) fn infer_outer(
    surface: &Surface<f64>,
    rings: &[Ring],
    file: FileBand,
) -> Result<Inferred, OuternessRefusal> {
    if !(geom_brep::is_analytic(surface) || matches!(surface, Surface::Nurbs(_))) {
        return Err(OuternessRefusal::UnsupportedChart);
    }
    let periods = periods(surface, file.band());
    let mut charted = Vec::with_capacity(rings.len());
    for (at, ring) in rings.iter().enumerate() {
        let image = image(surface, ring, file.band()).map_err(|refusal| match refusal {
            OuternessRefusal::OffWall(_, off) => OuternessRefusal::OffWall(at, off),
            other => other,
        })?;
        if image.winding != (0, 0) {
            return Err(OuternessRefusal::SeamDependent);
        }
        let area = signed_area(&image.poly);
        if area.abs() <= unread_area(surface, &image, Sides::Loose) {
            return Err(OuternessRefusal::BetweenSamples);
        }
        charted.push((image, area));
    }

    // The bounds that could hold the rest by how they turn. A sphere's own
    // may bound the region outside them all, turning alike.
    let sphere = matches!(surface, Surface::Sphere { .. });
    let opposed = |a: f64, b: f64| (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0);
    let holders: Vec<usize> = (0..charted.len())
        .filter(|&i| {
            sphere || (0..charted.len()).all(|j| i == j || opposed(charted[i].1, charted[j].1))
        })
        .collect();
    if holders.is_empty() {
        let alike = charted.windows(2).all(|w| !opposed(w[0].1, w[1].1));
        return Err(match surface {
            Surface::Torus { .. } if alike => OuternessRefusal::RoundTheTorus,
            _ => OuternessRefusal::OrientationContradicts,
        });
    }

    // Whether some containment is read nearer a boundary than it was
    // sampled: what the inference then finds against the bounds may be the
    // sampling's.
    let mut near = false;
    let against = |found: OuternessRefusal, near: bool| {
        if near {
            OuternessRefusal::BetweenSamples
        } else {
            found
        }
    };
    let mut outer = None;
    for i in holders {
        let (image, area) = &charted[i];
        let candidate = &image.poly;
        let mut contains_all = true;
        for (j, (other, other_area)) in charted.iter().enumerate() {
            if i == j {
                continue;
            }
            let Some(&probe) = other.poly.first() else {
                return Err(OuternessRefusal::NotOnePlace);
            };
            let probes = lifts(probe, candidate, periods);
            // How far the probe stands from the candidate's boundary: a ring
            // that reads Zero touches the other, and one in band leaves
            // containment undecided.
            let gap = probes
                .iter()
                .map(|&p| boundary_gap(surface, candidate, p))
                .fold(f64::INFINITY, min_bound);
            match file.read(Reading::RingContainment, gap) {
                Read::Apart => {}
                Read::Zero => return Err(OuternessRefusal::RingsTouch(gap)),
                Read::InBand => return Err(OuternessRefusal::UndecidableAtEps(gap)),
            }
            near |= probes.iter().any(|&p| beside_a_side(surface, image, p));
            if !probes.iter().any(|&p| contains(candidate, p)) {
                contains_all = false;
                break;
            }
            // The independent orientation signal: a hole reverses.
            if !opposed(*area, *other_area) {
                return Err(against(OuternessRefusal::OrientationContradicts, near));
            }
        }
        if contains_all {
            if outer.is_some() {
                return Err(against(OuternessRefusal::NoUniqueOuter, near));
            }
            outer = Some(i);
        }
    }
    let outer = outer.ok_or(against(OuternessRefusal::NoUniqueOuter, near))?;
    let closes = |i: usize| {
        let (image, area) = &charted[i];
        (area.abs(), unread_area(surface, image, Sides::Every))
    };
    let (least, left_out) = closes(outer);
    let ruled_out = (0..charted.len()).map(|i| {
        let (area, may_miss) = closes(i);
        i != outer && (!near || area + may_miss < least - left_out)
    });
    Ok(Inferred {
        outer,
        ruled_out: ruled_out.collect(),
    })
}

/// Whether the only bound `ring` of a torus face of `same_sense` `sense`
/// turns as a hole in it does, so that the face is what lies outside the
/// ring ([`OuternessRefusal::RoundTheTorus`]). A ring that winds, or whose
/// chart image does not read, is not said to.
pub(crate) fn outside_the_ring(
    surface: &Surface<f64>,
    sense: bool,
    ring: &Ring,
    file: FileBand,
) -> bool {
    matches!(surface, Surface::Torus { .. })
        && image(surface, ring, file.band()).is_ok_and(|image| {
            let area = signed_area(&image.poly);
            image.winding == (0, 0) && if sense { area < 0.0 } else { area > 0.0 }
        })
}

/// The copies of the chart point `p`, whole periods apart, that lie
/// within a period of `poly`'s box: the one point of the surface, at
/// every place the lifted polygon could hold it or pass near it.
fn lifts(p: Point2<f64>, poly: &[Point2<f64>], [per_u, per_v]: Periods) -> Vec<Point2<f64>> {
    let along = |x: f64, period: Option<Period<f64>>, at: fn(&Point2<f64>) -> f64| -> Vec<f64> {
        let Some(period) = period else {
            return vec![x];
        };
        let turn = period.length();
        let lo = poly.iter().map(at).fold(f64::INFINITY, f64::min);
        let hi = poly.iter().map(at).fold(f64::NEG_INFINITY, f64::max);
        let mut out = vec![period.near(x, lo) - turn];
        while let Some(&last) = out.last()
            && last <= hi
        {
            out.push(last + turn);
        }
        out
    };
    let vs = along(p.y, per_v, |q| q.y);
    along(p.x, per_u, |q| q.x)
        .into_iter()
        .flat_map(|x| vs.iter().map(move |&y| Point2::new(x, y)))
        .collect()
}

/// The seam refusal where `lifted`, the copy nearest `prev` in a channel of
/// `period`, still stands more than a quarter of it away (the sampling is
/// then too coarse to tell a wrap from a jump — an honest refusal, not
/// a guessed branch).
fn followed(period: Option<Period<f64>>, prev: f64, lifted: f64) -> Result<(), OuternessRefusal> {
    match period {
        Some(period) if (lifted - prev).abs() > 0.25 * period.length() => {
            Err(OuternessRefusal::SeamDependent)
        }
        _ => Ok(()),
    }
}

/// The shoelace signed area of a closed chart polygon.
fn signed_area(poly: &[Point2<f64>]) -> f64 {
    let mut acc = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        acc += a.x * b.y - b.x * a.y;
    }
    acc / 2.0
}

/// Crossing-number containment of `p` in the closed chart polygon.
fn contains(poly: &[Point2<f64>], p: Point2<f64>) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a.y > p.y) != (b.y > p.y) {
            let t = (p.y - a.y) / (b.y - a.y);
            if p.x < a.x + t * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

/// The sides of an image whose reach [`unread_area`] counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sides {
    /// Those that do not follow the boundary.
    Loose,
    Every,
}

/// The most that the boundary beside `sides` of `image` can add to its signed
/// area or take from it, in the chart's units: a side and the boundary beside
/// it close on no more than a circle as long as both.
fn unread_area(surface: &Surface<f64>, image: &Image, sides: Sides) -> f64 {
    let n = image.poly.len();
    (0..n)
        .filter(|&k| sides == Sides::Every || image.loose[k].is_some())
        .map(|k| {
            let (a, b) = (image.poly[k], image.poly[(k + 1) % n]);
            let flat = Flat::at(surface, a);
            let arc = image.loose[k].unwrap_or_else(|| {
                core::f64::consts::SQRT_2 * (flat.draw(b) - flat.draw(a)).norm()
            });
            let around = arc * (1.0 + core::f64::consts::FRAC_1_SQRT_2);
            let unit = min_bound(flat.area(), Flat::at(surface, b).area());
            // No arc, no area, at a pole as anywhere.
            if around > 0.0 {
                around.powi(2) / (4.0 * core::f64::consts::PI * unit)
            } else {
                0.0
            }
        })
        .sum()
}

/// Whether the boundary that a side of `image` stands for may pass on `p`'s
/// other side, in the surface's metric at `p`. One that the side follows stays
/// within half the side's length of it; any other stays where the way from the
/// side's one end to the other through it is no longer than the boundary.
fn beside_a_side(surface: &Surface<f64>, image: &Image, p: Point2<f64>) -> bool {
    let (flat, poly) = (Flat::at(surface, p), &image.poly);
    let p = flat.draw(p);
    (0..poly.len()).any(|i| {
        let side = [poly[i], poly[(i + 1) % poly.len()]].map(|q| flat.draw(q));
        let [a, b] = side;
        match image.loose[i] {
            Some(arc) => (p - a).norm() + (p - b).norm() <= arc,
            None => (p - on_side(a, b, p).1).norm() <= 0.5 * (b - a).norm(),
        }
    })
}

/// **How far the point of `surface` at `p` stands from the polygon's
/// boundary**, in metres: from the surface's point at the place of each side
/// that is nearest `p` in the metric there. That is a point of the drawn
/// boundary, so the gap is never shorter than the distance from it: one that
/// reads Zero is proved, and one that reads apart is so to first order, as far
/// as the metric at `p` holds.
fn boundary_gap(surface: &Surface<f64>, poly: &[Point2<f64>], p: Point2<f64>) -> f64 {
    let flat = Flat::at(surface, p);
    let q = flat.draw(p);
    // A lifted place read at its own copy on a spline wall that closes.
    let within = |uv: Point2<f64>| match surface {
        Surface::Nurbs(wall) => {
            let back = |x: f64, (lo, hi): (f64, f64)| {
                if x < lo || x > hi {
                    lo + (x - lo).rem_euclid(hi - lo)
                } else {
                    x
                }
            };
            Point2::new(
                back(uv.x, wall.knot_values_u().domain()),
                back(uv.y, wall.knot_values_v().domain()),
            )
        }
        _ => uv,
    };
    let at = |uv: Point2<f64>| {
        let uv = within(uv);
        surface.eval(uv.x, uv.y)
    };
    let here = at(p);
    (0..poly.len()).fold(f64::INFINITY, |best, i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (t, _) = on_side(flat.draw(a), flat.draw(b), q);
        min_bound(best, here.distance(at(a + (b - a) * t)))
    })
}

/// Where the segment from `a` to `b` comes nearest `p`: its parameter in
/// `[0, 1]`, and the point.
fn on_side(a: Point2<f64>, b: Point2<f64>, p: Point2<f64>) -> (f64, Point2<f64>) {
    let ab = b - a;
    let along = ab.norm_squared();
    let t = if along > 0.0 {
        ((p - a).dot(ab) / along).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (t, a + ab * t)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::uv_of;
    use crate::interpret::file_band;

    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    /// Rings of samples that their sides follow ([`super::Ring::followed`]).
    pub(super) fn infer_outer(
        surface: &Surface<f64>,
        rings: &[Vec<Point3<f64>>],
        file: crate::interpret::FileBand,
    ) -> Result<usize, super::OuternessRefusal> {
        let rings: Vec<_> = rings.iter().map(|points| ring(points)).collect();
        super::infer_outer(surface, &rings, file).map(|read| read.outer)
    }

    pub(super) fn ring(points: &[Point3<f64>]) -> super::Ring {
        super::Ring {
            points: points.to_vec(),
            arcs: vec![0.0; points.len()],
        }
    }

    fn plane() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    /// The closed-form inverse is the inverse: `eval ∘ uv_of = id` on
    /// every analytic kind the subset carries.
    #[test]
    fn the_chart_inverse_inverts_the_kernels_own_eval() {
        let surfaces = [
            plane(),
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(1.0, 2.0, 3.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.0, 0.0, -1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
            )),
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(-1.0, 0.0, 0.5),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
            },
        ];
        for s in &surfaces {
            for &(u, v) in &[(0.3, 0.7), (-1.1, 0.2), (2.5, -0.4)] {
                let p = s.eval(u, v);
                let uv = uv_of(s, p, file_band(1e-9, Tol::witness())).expect("a chart preimage");
                let back = s.eval(uv.x, uv.y);
                assert!(
                    (back - p).norm() < 1e-12,
                    "{s:?} at ({u}, {v}): round trip {back:?} vs {p:?}"
                );
            }
        }
    }

    /// A square with a square hole: containment picks the outer ring,
    /// and the orientation signal agrees with it.
    #[test]
    fn a_ring_inside_a_ring_infers_the_container_as_outer() {
        let outer: Vec<Point3<f64>> = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        let hole: Vec<Point3<f64>> = [(1.0, 1.0), (1.0, 2.0), (2.0, 2.0), (2.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        assert_eq!(
            infer_outer(
                &plane(),
                &[outer.clone(), hole.clone()],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Ok(0)
        );
        assert_eq!(
            infer_outer(
                &plane(),
                &[hole, outer],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Ok(1)
        );
    }

    /// **A ring is one ring at every whole period**: a hole and an outer
    /// bound whose samples start on either side of the azimuth cut lift
    /// onto different turns, and still nest, in either order.
    #[test]
    fn a_ring_nests_whichever_turn_its_samples_lift_onto() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        // A chart rectangle's corners and sides, walked from its corner.
        let rect = |(u0, u1): (f64, f64), (v0, v1): (f64, f64)| -> Vec<Point3<f64>> {
            let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1), (u0, v0)];
            corners
                .windows(2)
                .flat_map(|w| (0..16).map(move |k| (w[0], w[1], f64::from(k) / 16.0)))
                .map(|((ua, va), (ub, vb), t)| {
                    cylinder.eval(ua + (ub - ua) * t, va + (vb - va) * t)
                })
                .collect()
        };
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        for start in [2.0, 3.0, 3.3, 9.0] {
            let outer = rect((start, start + 2.5), (0.0, 1.0));
            for (u0, u1) in [(0.1, 0.4), (0.5, 1.5), (1.4, 2.2)] {
                // A hole runs the other way round.
                let hole = rect((start + u1, start + u0), (0.3, 0.6));
                let what = format!("outer from {start}, hole at {u0}..{u1}");
                let both = [outer.clone(), hole.clone()];
                assert_eq!(infer_outer(&cylinder, &both, file), Ok(0), "{what}");
                assert_eq!(
                    infer_outer(&cylinder, &[hole, outer.clone()], file),
                    Ok(1),
                    "{what}, stated last"
                );
            }
        }
    }

    /// The azimuth a seam takes: the preferred one where it reads apart from
    /// every ring, the middle of the clearest gap otherwise, across the cut
    /// too, and none where the rings together leave no gap.
    #[test]
    fn a_seam_azimuth_clears_every_ring_or_there_is_none() {
        use super::{NoClearAzimuth, Swept, clear_azimuth, swept};
        use geom::Curve3;
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let turn = core::f64::consts::TAU;
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let circle = |size: f64| {
            Curve3::Circle(geom::Circle::new(
                frame.with_origin(Point3::new(0.0, 0.0, 0.3)),
                geom_core::Size::new(size).unwrap(),
            ))
        };
        let arcs = |spans: &[(f64, f64)]| -> Vec<Swept> {
            spans
                .iter()
                .flat_map(|&span| swept(frame, 1.0, (&circle(1.0), span)).unwrap())
                .collect()
        };
        assert_eq!(clear_azimuth(0.0, &[], file), Ok(0.0));
        let clear = |spans: &[(f64, f64)]| clear_azimuth(0.0, &arcs(spans), file);
        assert_eq!(clear(&[(0.5, 1.0), (4.0, 5.0)]), Ok(0.0));
        let at = |spans: &[(f64, f64)], want: f64| {
            let got = clear(spans).unwrap();
            assert!((got - want).abs() < 0.03, "{spans:?}: {got} for {want}");
        };
        // One ring astride zero leaves the far side.
        at(&[(-0.5, 0.5)], core::f64::consts::PI);
        // The same ring lifted a turn on, and a second narrowing the gap.
        at(
            &[(turn - 0.5, turn + 0.5), (1.0, 3.0)],
            0.5 * (3.0 + turn - 0.5),
        );
        // A ring all but a tenth of the way round.
        at(&[(-0.2, turn - 0.3)], turn - 0.25);
        assert_eq!(
            clear(&[(-1.0, 2.5), (2.0, 5.5)]),
            Err(NoClearAzimuth::NoGap)
        );
        // An azimuth in the band of a ring is not clear of it.
        let beside = clear(&[(3.0 * file.band().zero(), 1.0)]).unwrap();
        assert!(beside > 1.0, "{beside}");
        // The negative nappe's azimuth is the one opposite.
        let mirrored = swept(frame, -1.0, (&circle(1.0), (0.1, 0.2))).unwrap();
        assert!(mirrored.iter().all(|r| r.clearance(0.15) > 0.9));
        // An edge through the axis has no range.
        let through = Curve3::line(
            Point3::new(-1.0, 0.0, 0.0),
            geom_core::UnitVec3::stated(Vec3::new(1.0, 0.0, 0.0)).unwrap(),
        );
        assert!(swept(frame, 1.0, (&through, (0.0, 2.0))).is_none());
    }

    /// Two disjoint rings have no container: refused, not guessed.
    #[test]
    fn disjoint_rings_refuse() {
        let a: Vec<Point3<f64>> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        // The other way round: two that turn alike contradict, wherever they lie.
        let b: Vec<Point3<f64>> = a
            .iter()
            .rev()
            .map(|p| Point3::new(p.x + 5.0, p.y, 0.0))
            .collect();
        assert_eq!(
            infer_outer(
                &plane(),
                &[a, b],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Err(super::OuternessRefusal::NoUniqueOuter)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod review_outerness {
    use super::tests::infer_outer;
    use super::{OuternessRefusal, uv_of};
    use crate::interpret::file_band;
    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    fn cyl() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }
    fn ring_on_cyl(u0: f64, u1: f64, z0: f64, z1: f64, n: usize) -> Vec<Point3<f64>> {
        // Rectangle in (u,z), traversed CCW, sampled n per side.
        let mut out = Vec::new();
        let f = |u: f64, z: f64| Point3::new(u.cos(), u.sin(), z);
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u0 + (u1 - u0) * t, z0));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u1, z0 + (z1 - z0) * t));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u1 - (u1 - u0) * t, z1));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u0, z1 - (z1 - z0) * t));
        }
        out
    }
    fn lat_ring(sphere_r: f64, lat: f64, n: usize, ccw: bool) -> Vec<Point3<f64>> {
        (0..n)
            .map(|i| {
                let u = 2.0 * core::f64::consts::PI * (i as f64) / (n as f64);
                let u = if ccw { u } else { -u };
                Point3::new(
                    sphere_r * lat.cos() * u.cos(),
                    sphere_r * lat.cos() * u.sin(),
                    sphere_r * lat.sin(),
                )
            })
            .collect()
    }

    /// **A ring in band is offered only what reads it apart** (item 3 of
    /// the third review): containment passes only apart, and the ε_in an
    /// ambiguity would offer to read the two as one reads them touching,
    /// which refuses too. So the ending names no `ε_in ≥`, and re-reading
    /// at the gap does touch.
    #[test]
    fn a_ring_in_band_is_offered_only_what_reads_it_apart() {
        use crate::interpret::FileBand;
        let file = FileBand::new(1e-9, Tol::witness()).unwrap();
        let mut rings = [
            ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8),
            ring_on_cyl(3.0 * file.band().zero(), 1.0, 0.3, 0.6, 8),
        ];
        // A hole reverses, from the same first point.
        rings[1][1..].reverse();
        let got = infer_outer(&cyl(), &rings, file);
        let Err(refusal @ OuternessRefusal::UndecidableAtEps(gap)) = got else {
            panic!("a ring three band-zeros off reads in band: {got:?}");
        };
        let text = refusal.refused(7, &[], file).render();
        assert!(text.contains("must stand apart"), "{text}");
        assert!(
            !text.contains('≥'),
            "nothing that reads the two as one: {text}"
        );
        assert!(
            text.contains("import with ε_in below") || text.contains("tighten the tolerance"),
            "a lever that reads them apart: {text}"
        );
        let at = FileBand::new(gap * 1.01, Tol::witness()).unwrap();
        let reread = infer_outer(&cyl(), &rings, at);
        assert!(
            matches!(reread, Err(OuternessRefusal::RingsTouch(_))),
            "at the ε_in an ambiguity would offer, the rings touch: {reread:?}"
        );
    }

    /// A tube closed in `u`, radius 1 to 1.2 and round to the spline's
    /// first derivative, `u` over `[0, 4]` and `z` from 0 to 1.
    fn closed_tube() -> Surface<f64> {
        let (k, d) = (
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0],
                2,
            )
            .unwrap(),
            [
                (1.0, 0.0),
                (1.0, 1.0),
                (-1.0, 1.0),
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 0.0),
            ],
        );
        let net = geom::NurbsSurface::new(
            k,
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            d.iter()
                .flat_map(|&(x, y)| {
                    [(1.0, 0.0), (1.2, 1.0)].map(|(r, z)| Point3::new(r * x, r * y, z))
                })
                .collect(),
            vec![1.0; 12],
        )
        .unwrap();
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// The images of a chart polygon's sides on `s`, 16 samples to a side.
    fn drawn(s: &Surface<f64>, corners: &[(f64, f64)]) -> Vec<Point3<f64>> {
        let n = corners.len();
        (0..n)
            .flat_map(|i| {
                let ((u0, v0), (u1, v1)) = (corners[i], corners[(i + 1) % n]);
                (0..16).map(move |k| {
                    let f = f64::from(k) / 16.0;
                    s.eval((u0 + (u1 - u0) * f).rem_euclid(4.0), v0 + (v1 - v0) * f)
                })
            })
            .collect()
    }

    /// **A spline wall closed on itself wraps by its knot domain**: a ring
    /// on its seam is read whole, inside a bound that walks the seam out and
    /// back and inside one that crosses it, whichever is given first; one
    /// that goes round winds once.
    #[test]
    fn a_closed_spline_wall_reads_its_rings_across_its_seam() {
        let tube = closed_tube();
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let seamed = drawn(&tube, &[(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)]);
        let across = drawn(&tube, &[(3.0, 0.1), (5.0, 0.1), (5.0, 0.9), (3.0, 0.9)]);
        let on_seam = drawn(&tube, &[(3.7, 0.3), (3.7, 0.6), (4.3, 0.6), (4.3, 0.3)]);
        let clear = drawn(&tube, &[(1.5, 0.3), (1.5, 0.6), (2.0, 0.6), (2.0, 0.3)]);
        for (outer, hole) in [(&seamed, &clear), (&across, &on_seam)] {
            let rings = [outer.clone(), hole.clone()];
            assert_eq!(infer_outer(&tube, &rings, file), Ok(0));
            let [outer, hole] = rings;
            assert_eq!(infer_outer(&tube, &[hole, outer], file), Ok(1));
        }
        assert_eq!(
            infer_outer(&tube, &[across, clear], file),
            Err(OuternessRefusal::NoUniqueOuter),
            "a ring clear of the bound"
        );
        for (rim, winding) in [
            (vec![(0.0, 0.5), (2.0, 0.5)], (1, 0)),
            (vec![(4.0, 0.5), (2.0, 0.5)], (-1, 0)),
        ] {
            let there = drawn(&tube, &rim);
            // The second half of the turn, from where the first one ends.
            let (a, b) = (rim[0].0, rim[1].0);
            let on = drawn(&tube, &[(b, 0.5), (2.0 * b - a, 0.5)]);
            let ring: Vec<_> = there[..16].iter().chain(&on[..16]).copied().collect();
            let image = super::image(&tube, &super::tests::ring(&ring), file.band()).unwrap();
            assert_eq!(image.winding, winding);
        }
    }

    /// **A wall that passes one point twice names no place there**, and one
    /// read at its own knots names the parameter it was evaluated at.
    #[test]
    fn a_spline_walls_foot_is_the_one_place_of_the_point() {
        let k = |v: Vec<f64>, d| geom_core::spline::KnotVector::clamped(v, d).unwrap();
        // A ribbon whose cubic section crosses itself, standing in `z`.
        let ribbon = geom::NurbsSurface::new(
            k(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3),
            k(vec![0.0, 0.0, 1.0, 1.0], 1),
            [(-1.0, 0.0), (3.0, 2.0), (-3.0, 2.0), (1.0, 0.0)]
                .iter()
                .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
                .collect(),
            vec![1.0; 8],
        )
        .unwrap();
        // Its section is symmetric in `x`, so it crosses itself where `x` is
        // zero off the middle.
        let x = |t: f64| ribbon.eval(t, 0.0).x;
        let (mut lo, mut hi) = (0.01, 0.4);
        assert!(x(lo) * x(hi) < 0.0, "a crossing between");
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if x(mid) * x(lo) > 0.0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        let s = Surface::Nurbs(std::sync::Arc::new(ribbon));
        let band = file_band(1e-9, Tol::witness());
        assert!(uv_of(&s, s.eval(lo, 0.5), band).is_none(), "the crossing");
        for (u, v) in [(0.0, 0.0), (0.05, 0.5), (0.5, 0.25), (1.0, 1.0)] {
            let foot = uv_of(&s, s.eval(u, v), band).expect("one place");
            assert!(
                (foot.x - u).abs() < 1e-9 && (foot.y - v).abs() < 1e-9,
                "{foot:?}"
            );
        }
        let past = 10.0 * band.unwrap().escalate();
        let off = s.eval(0.5, 0.5) + Vec3::new(0.0, past, 0.0);
        assert!(uv_of(&s, off, band).is_none(), "a point off the wall");
    }

    /// A flat wall a metre high whose rulings lean `lean` to 1, `u` and `v` over
    /// `[0, 1]`.
    fn leaning(lean: f64) -> Surface<f64> {
        let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let p = |x, y| Point3::new(x, y, 0.0);
        let net = vec![p(0.0, 0.0), p(lean, 1.0), p(1.0, 0.0), p(1.0 + lean, 1.0)];
        let net = geom::NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// The images of a chart polygon's sides on `s`, 16 samples to a side.
    fn sided(s: &Surface<f64>, corners: &[(f64, f64)]) -> Vec<Point3<f64>> {
        let n = corners.len();
        let side = |i: usize| (corners[i], corners[(i + 1) % n]);
        (0..16 * n)
            .map(|k| {
                let ((u0, v0), (u1, v1)) = side(k / 16);
                let f = (k % 16) as f64 / 16.0;
                s.eval(u0 + (u1 - u0) * f, v0 + (v1 - v0) * f)
            })
            .collect()
    }

    /// **A gap between two bounds is read as long as it is, on a wall whose
    /// rulings lean**: at 5 to 1, where a step across the wall is a fifth as
    /// long as one along either of the chart's directions.
    ///
    /// Mutant: the gap read by the shorter of the chart's two speeds.
    #[test]
    fn a_gap_on_a_leaning_wall_is_as_long_as_it_is() {
        let wall = leaning(5.0);
        let file = crate::interpret::FileBand::new(1e-6, Tol::witness()).unwrap();
        let zero = file.band().zero();
        let outer = sided(&wall, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        // The side at `u = 0` runs along (5, 1): a step in `u` stands
        // 1/√26 of itself off it.
        let square = 26.0_f64.sqrt();
        for gap in [0.5 * zero, 5.0 * zero, 50.0 * zero] {
            let u = gap * square;
            let hole = sided(&wall, &[(u, 0.4), (0.4, 0.6), (0.4, 0.4)]);
            let got = infer_outer(&wall, &[outer.clone(), hole], file);
            let read = match got {
                Err(OuternessRefusal::RingsTouch(read)) if gap <= zero => read,
                Err(OuternessRefusal::UndecidableAtEps(read)) if gap < 10.0 * zero => read,
                Ok(0) if gap > 10.0 * zero => gap,
                other => panic!("{gap:e} m apart: {other:?}"),
            };
            assert!((read - gap).abs() < 1e-3 * gap, "{gap:e} read as {read:e}");
        }
    }

    /// **What a side's samples do not follow decides nothing**: a boundary
    /// that waves between two samples across a hole's place beside it leaves
    /// which holds which undecided, and one it stays clear of is read.
    ///
    /// Mutant: a contradiction found by the polygon of samples alone.
    #[test]
    fn a_boundary_that_waves_between_its_samples_decides_nothing_beside_it() {
        let wall = leaning(0.0);
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let outer = sided(&wall, &[(0.2, 0.0), (1.0, 0.0), (1.0, 1.0), (0.2, 1.0)]);
        let square = |u: f64| {
            sided(
                &wall,
                &[(u, 0.5), (u, 0.52), (u + 0.02, 0.52), (u + 0.02, 0.5)],
            )
        };
        let mut waving = super::tests::ring(&outer);
        // Each sixteenth of the side at `u = 0.2` runs out to `u = 0` and back.
        for arc in &mut waving.arcs[48..64] {
            *arc = 0.45;
        }
        let holds = |outer: &super::Ring, u: f64| {
            let rings = [outer.clone(), super::tests::ring(&square(u))];
            super::infer_outer(&wall, &rings, file).map(|read| read.outer)
        };
        let straight = super::tests::ring(&outer);
        assert_eq!(holds(&straight, 0.1), Err(OuternessRefusal::NoUniqueOuter));
        assert_eq!(holds(&waving, 0.1), Err(OuternessRefusal::BetweenSamples));
        assert!(!OuternessRefusal::BetweenSamples.decided());
        assert_eq!(holds(&waving, 0.8), Ok(0), "clear of the waves");
    }

    /// **What the samples read rules a bound out only as far as they reach**:
    /// a small ring beside another's side is ruled out by how little it
    /// closes, and one that closes nearly as much is not.
    ///
    /// Mutants: every bound but the one read as outer ruled out; none ruled
    /// out beside a side.
    #[test]
    fn a_ring_read_beside_a_side_is_ruled_out_only_by_what_it_closes() {
        let wall = leaning(0.0);
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let read = |a: f64, b: f64| {
            let outer = sided(&wall, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            let hole = sided(&wall, &[(a, a), (a, b), (b, b), (b, a)]);
            let rings = [outer, hole].map(|points| super::tests::ring(&points));
            super::infer_outer(&wall, &rings, file).unwrap()
        };
        let small = read(0.01, 0.1);
        assert_eq!((small.outer, small.ruled_out), (0, vec![false, true]));
        let wide = read(0.01, 0.99);
        assert_eq!((wide.outer, wide.ruled_out), (0, vec![false, false]));
        let clear = read(0.2, 0.95);
        assert_eq!((clear.outer, clear.ruled_out), (0, vec![false, true]));
    }

    /// **A spline wall that ends in a point holds its bounds**: a hole beside
    /// the pole, and one across the wall from it, inside a bound that runs up
    /// to the pole and down again, whichever is given first.
    ///
    /// Mutant: the pole read at one place of the side it is.
    #[test]
    fn a_bound_through_a_spline_walls_pole_holds_what_is_beside_it() {
        let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let p = |x, y| Point3::new(x, y, 0.0);
        let net = vec![p(0.0, 0.0), p(0.0, 1.0), p(1.0, 0.0), p(0.0, 1.0)];
        let net = geom::NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
        let wall = Surface::Nurbs(std::sync::Arc::new(net));
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let outer = sided(&wall, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        // The side at the pole is one point, stated once.
        let outer: Vec<_> = outer[..33].iter().chain(&outer[49..]).copied().collect();
        for (u, v) in [(0.9, 0.95), (0.05, 0.95), (0.5, 0.2)] {
            let (du, dv) = (0.05, 0.02);
            let hole = sided(&wall, &[(u, v), (u, v + dv), (u + du, v + dv), (u + du, v)]);
            let both = [outer.clone(), hole.clone()];
            assert_eq!(infer_outer(&wall, &both, file), Ok(0), "({u}, {v})");
            assert_eq!(infer_outer(&wall, &[hole, outer.clone()], file), Ok(1));
        }
        // From the pole on, too.
        let turned: Vec<_> = outer[32..].iter().chain(&outer[..32]).copied().collect();
        let hole = sided(
            &wall,
            &[(0.9, 0.95), (0.9, 0.97), (0.95, 0.97), (0.95, 0.95)],
        );
        assert_eq!(infer_outer(&wall, &[turned, hole], file), Ok(0));
    }

    /// **A bound off its spline wall says which one and how far.**
    #[test]
    fn a_bound_off_its_spline_wall_says_how_far() {
        let wall = leaning(0.0);
        let file = crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap();
        let outer = sided(&wall, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let hole = sided(&wall, &[(0.4, 0.4), (0.4, 0.6), (0.6, 0.6), (0.6, 0.4)]);
        let hole: Vec<_> = hole.iter().map(|&p| p + Vec3::unit_z() * 1e-3).collect();
        let got = infer_outer(&wall, &[outer, hole], file).unwrap_err();
        assert!(
            matches!(got, OuternessRefusal::OffWall(1, off) if (off - 1e-3).abs() < 1e-9),
            "{got:?}"
        );
        let said = got.refused(7, &[8, 9], file).render();
        assert!(
            said.contains("BoundOnWall") && said.contains("#9"),
            "{said}"
        );
    }

    #[test]
    fn review_six_refusals_fire() {
        // 1. UnsupportedChart is an approximated surface's: skipped (no
        //    file states one).
        // 2. SeamDependent: a ring encircling the cylinder axis.
        let wrap: Vec<Point3<f64>> = (0..64)
            .map(|i| {
                let u = 2.0 * core::f64::consts::PI * (i as f64) / 64.0;
                Point3::new(u.cos(), u.sin(), 0.0)
            })
            .collect();
        let inner = ring_on_cyl(0.5, 1.0, 0.2, 0.4, 8);
        assert_eq!(
            infer_outer(
                &cyl(),
                &[wrap, inner.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::SeamDependent),
            "wrap ring"
        );
        // 3. A ring whose first sample lies on the candidate's boundary
        //    (gap 0) or within its band's zero touches it; one in the band
        //    leaves containment undecided.
        let file = crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap();
        let zero = file.band().zero();
        let outer = ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8);
        for (u0, want) in [(0.0, "touch"), (1e-12, "touch"), (3.0 * zero, "band")] {
            // A hole reverses, from the same first point.
            let mut hole = ring_on_cyl(u0, 1.0, 0.3, 0.6, 8);
            hole[1..].reverse();
            let got = infer_outer(&cyl(), &[outer.clone(), hole], file);
            let read = match got {
                Err(OuternessRefusal::RingsTouch(gap)) if gap <= zero => "touch",
                Err(OuternessRefusal::UndecidableAtEps(gap)) if gap > zero && gap < 10.0 * zero => {
                    "band"
                }
                _ => "other",
            };
            assert_eq!(read, want, "a ring {u0:e} off the outer bound: {got:?}");
        }
        // 4. OrientationContradicts: inner ring wound the SAME way.
        let mut inner_same = ring_on_cyl(0.5, 1.0, 0.2, 0.4, 8);
        let outer2 = ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8);
        // same CCW winding as outer => contradiction
        assert_eq!(
            infer_outer(
                &cyl(),
                &[outer2.clone(), inner_same.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::OrientationContradicts),
            "same-wound inner"
        );
        // and reversed is accepted with outer index 0:
        inner_same.reverse();
        assert_eq!(
            infer_outer(
                &cyl(),
                &[outer2, inner_same],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Ok(0)
        );
        // 5. NoUniqueOuter: disjoint rings.
        let a = ring_on_cyl(0.0, 0.5, 0.0, 0.5, 8);
        let mut b = ring_on_cyl(1.0, 1.5, 0.0, 0.5, 8);
        b.reverse();
        assert_eq!(
            infer_outer(
                &cyl(),
                &[a, b],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::NoUniqueOuter),
            "disjoint"
        );
        // 6. ThroughPole: a ring sample AT the sphere pole.
        let sph = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let mut polar = lat_ring(1.0, 1.2, 16, true);
        polar[3] = Point3::new(0.0, 0.0, 1.0); // the pole
        let low = lat_ring(1.0, -0.5, 16, false);
        assert_eq!(
            infer_outer(
                &sph,
                &[polar, low.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::ThroughPole),
            "pole sample"
        );
        // 7. A ring ENCLOSING the pole (full latitude circle) wraps u:
        //    SeamDependent, refused not guessed.
        let cap = lat_ring(1.0, 1.4, 64, true);
        assert_eq!(
            infer_outer(
                &sph,
                &[cap, low],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::SeamDependent),
            "pole-enclosing ring"
        );
    }

    /// **A cone's bounds seen along its axis**: one that runs through the
    /// apex holds a hole, whichever is given first, where the chart has no
    /// answer. Bounds that nest as a band's rims do, or stand apart, or on
    /// different nappes, have no outer one, and a bound on both nappes is
    /// not read.
    #[test]
    fn a_cones_bounds_are_read_through_its_apex() {
        use super::{
            AlongTheAxis, OuternessRefusal, outer_along_the_axis, tests::infer_outer,
            tests::ring as sides,
        };
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        // The point over `(x, y)` on the nappe `side`.
        let on = |(x, y): (f64, f64), side: f64| Point3::new(x, y, side * x.hypot(y));
        let ring = |at: &[(f64, f64)], side: f64| -> Vec<Point3<f64>> {
            at.iter().map(|&p| on(p, side)).collect()
        };
        let half = ring(
            &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0)],
            1.0,
        );
        let hole =
            |x: f64, side: f64| ring(&[(x, 1.0), (x, 1.5), (x + 0.5, 1.5), (x + 0.5, 1.0)], side);
        // Three corners about the axis, a third of a turn apart.
        let about = |r: f64| {
            let (c, s) = (0.5 * r, 0.75_f64.sqrt() * r);
            ring(&[(r, 0.0), (-c, s), (-c, -s)], 1.0)
        };
        let mut inner = about(1.0);
        inner.reverse();
        // The same rims at twelve corners, whose winding reads.
        let round = |r: f64, turn: f64| {
            let at = |k: i32| turn * f64::from(k) * core::f64::consts::TAU / 12.0;
            let at = (0..12).map(at).map(|a| (r * a.cos(), r * a.sin()));
            ring(&at.collect::<Vec<_>>(), 1.0)
        };
        let mut across = half.clone();
        across.push(on((-1.0, 0.5), -1.0));
        let file = crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap();
        let read = |rings: &[Vec<Point3<f64>>]| {
            let rings: Vec<_> = rings.iter().map(|at| sides(at)).collect();
            let along = AlongTheAxis::of(&cone).unwrap();
            let seen = |ring: &super::Ring| {
                let points = ring.points.iter().map(|&p| along.point(p));
                sides(&points.collect::<Vec<_>>())
            };
            let seen: Vec<_> = rings.iter().map(seen).collect();
            outer_along_the_axis(&cone, (&rings, &seen), file).map(|read| read.outer)
        };

        let (a, b) = (half.clone(), hole(0.5, 1.0));
        let chart = infer_outer(&cone, &[a.clone(), b.clone()], file);
        assert_eq!(chart, Err(OuternessRefusal::ThroughPole), "the chart's");
        assert_eq!(read(&[a.clone(), b.clone()]), Ok(0), "the bound first");
        assert_eq!(read(&[b.clone(), a.clone()]), Ok(1), "the hole first");
        for (what, rings, want) in [
            (
                "a band's rims",
                [about(3.0), inner],
                OuternessRefusal::SeamDependent,
            ),
            (
                "a band's rims, each read round the axis",
                [round(3.0, 1.0), round(1.0, -1.0)],
                OuternessRefusal::SeamDependent,
            ),
            (
                "a hole that turns as the bound does",
                [a.clone(), b.iter().rev().copied().collect()],
                OuternessRefusal::OrientationContradicts,
            ),
            (
                "a hole outside",
                [a.clone(), hole(9.0, 1.0)],
                OuternessRefusal::NoUniqueOuter,
            ),
            (
                "a hole on the other nappe",
                [a, hole(0.5, -1.0)],
                OuternessRefusal::NoUniqueOuter,
            ),
            (
                "a bound on both nappes",
                [across, b],
                OuternessRefusal::ThroughPole,
            ),
        ] {
            assert_eq!(read(&rings), Err(want), "{what}");
        }
    }
}
