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
//!   ([`uv_of`], `geom::Surface::chart_point` at the file's band),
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

use geom::{Curve3, Surface};
use geom_core::interval::min_bound;
use geom_core::predicate::Band;

use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use geom_core::{Point2, Point3};

/// Why an outerness inference could not answer (module docs). Carries
/// no entity ids — the caller names the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OuternessRefusal {
    /// A ring point does not invert into the face surface's chart (off
    /// the surface, or at a chart singularity where the inverse is not
    /// a function).
    NotOnChart,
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
    /// Whether one ring holds another turns on what a boundary does between
    /// two samples of it, the ring's probe being as near.
    BetweenSamples,
    /// A ring turns the same way as the bound that holds it, or no bound
    /// turns against all the rest on a surface where one must: a hole
    /// reverses.
    OrientationContradicts,
    /// No bound of a torus face is its outer one by the way they turn: every
    /// one turns one way, or the only one turns as a hole does. The face
    /// outside them all goes round the torus both ways.
    RoundTheTorus,
    /// The chart is one the closed-form inverse does not cover: a
    /// spline face's. `entities::curved_bounds` refuses such a face with
    /// several bounds before it asks here.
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
            Self::NotOnChart
            | Self::SeamDependent
            | Self::UndecidableAtEps(_)
            | Self::RingsTouch(_)
            | Self::BetweenSamples
            | Self::UnsupportedChart => false,
        }
    }

    /// **The import door's error for this refusal at face `id`**: a
    /// containment distance that does not read apart is an interpretation
    /// refusal at the file band `file` (touching where it reads Zero, in
    /// band where it does not decide; either way only the levers that
    /// read the rings apart are offered, since this act needs them
    /// apart), and every other refusal a typed topology defect.
    pub(crate) fn refused(self, id: u64, file: FileBand) -> crate::StepImportError {
        let what = match self {
            Self::RingsTouch(gap) => {
                return file.refused(id, file.touching(Reading::RingContainment, gap));
            }
            Self::UndecidableAtEps(gap) => {
                return file.refused(id, file.apart_in_band(Reading::RingContainment, gap));
            }
            Self::NotOnChart => {
                "a face bound whose ring does not lie on the face's own surface chart \
                 — outerness cannot be inferred from a ring that is not there"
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
                "a face with two bounds so near each other that the points the import \
                 samples them at do not say which holds which. Recourse: state one bound \
                 as the FACE_OUTER_BOUND"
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
                "a face on a surface whose chart has no closed-form inverse, so \
                 outerness cannot be inferred (state FACE_OUTER_BOUND instead)"
            }
        };
        crate::StepImportError::Topology { id, what }
    }
}

/// The chart preimage of `p` on `surface`: geom's reading
/// ([`Surface::chart_point`]) at the file's band ([`crate::interpret::file_band`]), kept
/// only where it names one point. `None` for a chart with no closed
/// form (NURBS), a point whose preimage is not a point (a pole or the
/// apex, where every azimuth maps to one place, decided at the band),
/// or no band.
pub(crate) fn uv_of(
    surface: &Surface<f64>,
    p: Point3<f64>,
    band: Option<Band>,
) -> Option<Point2<f64>> {
    let read = surface.chart_point(p, band?).ok()?;
    (!read.singular && read.uv.x.is_finite() && read.uv.y.is_finite()).then_some(read.uv)
}

/// Whether the chart wraps in u / v — where a wrapping ring image is
/// seam-dependent (module docs).
pub(crate) fn periodic(surface: &Surface<f64>) -> (bool, bool) {
    match surface {
        Surface::Plane { .. } => (false, false),
        Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. } => (true, false),
        Surface::Torus { .. } => (true, true),
        // The conservative answer for a chart this module cannot
        // invert: assume both directions wrap, as the spline arm does.
        Surface::Nurbs(_) | Surface::Approx(_) => (true, true),
    }
}

/// A lower bound on the chart's local metric over `samples`:
/// `min(|∂S/∂u|, |∂S/∂v|)`, the factor that carries a tolerance in
/// meters into one in chart parameters.
fn metric_floor(surface: &Surface<f64>, samples: &[Point2<f64>]) -> f64 {
    samples.iter().fold(f64::INFINITY, |acc, uv| {
        // One jet per sample, two fields off it — the two partials are
        // wanted at the same `(u, v)`, and asking twice would evaluate
        // a NURBS chart's whole jet twice to keep one field of each.
        let j = surface.jet(uv.x, uv.y);
        min_bound(acc, min_bound(j.du.norm(), j.dv.norm()))
    })
}

/// One bound's chart image: its polygon, lifted continuously, and how
/// often it winds each period.
pub(crate) struct Image {
    /// The chart samples, in traversal order (unwrapped continuously in
    /// each periodic direction).
    poly: Vec<Point2<f64>>,
    /// The whole periods its closed walk gains in `(u, v)`: `(0, 0)` for
    /// a ring that bounds a region of the chart.
    pub(crate) winding: (i32, i32),
}

/// The chart image of the closed ring `ring`, its 3-D samples in
/// traversal order.
///
/// # Errors
///
/// [`OuternessRefusal::NotOnChart`] for a sample with no one preimage,
/// [`OuternessRefusal::SeamDependent`] for samples too sparse to unwrap.
pub(crate) fn image(
    surface: &Surface<f64>,
    ring: &[Point3<f64>],
    band: Band,
) -> Result<Image, OuternessRefusal> {
    let mut poly: Vec<Point2<f64>> = Vec::with_capacity(ring.len());
    let lifted = |prev, uv| lifted(surface, prev, uv);
    for &p in ring {
        let uv = uv_of(surface, p, Some(band)).ok_or(OuternessRefusal::NotOnChart)?;
        poly.push(match poly.last() {
            Some(&prev) => lifted(prev, uv)?,
            None => uv,
        });
    }
    let (Some(&first), Some(&last)) = (poly.first(), poly.last()) else {
        return Err(OuternessRefusal::NotOnChart);
    };
    // The walk closed on its first sample: whole periods, up to sampling
    // arithmetic, in each periodic direction, and nothing in the others.
    let closed = lifted(last, first)?;
    let turn = geom_core::period::Period::<f64>::angle().length();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a whole number no larger than the sample count"
    )]
    let turns = |d: f64| (d / turn).round() as i32;
    let winding = (turns(closed.x - first.x), turns(closed.y - first.y));
    Ok(Image { poly, winding })
}

/// `uv` on the branch of each of `surface`'s angles that is continuous with
/// `prev` ([`unwrap`]).
fn lifted(
    surface: &Surface<f64>,
    prev: Point2<f64>,
    mut uv: Point2<f64>,
) -> Result<Point2<f64>, OuternessRefusal> {
    let (per_u, per_v) = periodic(surface);
    if per_u {
        uv.x = unwrap(prev.x, uv.x)?;
    }
    if per_v {
        uv.y = unwrap(prev.y, uv.y)?;
    }
    Ok(uv)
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
    let mut runs: Vec<Vec<Point2<f64>>> = Vec::new();
    // The run being walked, and the parameter it has reached.
    let mut run: Vec<Point2<f64>> = Vec::new();
    let mut from = trim.0;
    for next in walk(carrier, trim) {
        let least = (next - from) * geom_core::pow2(-30);
        let mut ahead = vec![next];
        while let Some(&t) = ahead.last() {
            let read = uv_of(surface, carrier.eval(t), Some(band));
            let lift = read.map(|uv| run.last().map_or(Ok(uv), |&prev| lifted(surface, prev, uv)));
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
        let off = (geom_core::period::Period::<f64>::angle().near(u, self.at) - self.at).abs();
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
    let period = geom_core::period::Period::<f64>::angle();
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
/// **What it finds is the outer bound, and what it refuses is no finding
/// against a bound that the file states outer**: a refusal can be the
/// sampling's, whatever [`OuternessRefusal::decided`] says of it.
///
/// # Errors
///
/// [`infer_outer`]'s in that plane; [`OuternessRefusal::NotOnChart`] for a
/// sample off the cone or a ring on both nappes, and for a surface that is
/// no cone; [`OuternessRefusal::NoUniqueOuter`] for rings on different
/// nappes; and [`OuternessRefusal::SeamDependent`] for one that goes round
/// the axis inside another, or whose samples do not say that it does not: the
/// two may be a band's rims.
pub(crate) fn outer_along_the_axis(
    surface: &Surface<f64>,
    rings: &[Vec<Point3<f64>>],
    file: FileBand,
) -> Result<usize, OuternessRefusal> {
    let Surface::Cone(cone) = surface else {
        return Err(OuternessRefusal::NotOnChart);
    };
    let band = file.band();
    let (apex, axis) = (cone.apex(), cone.axis());
    let mut nappe = None;
    let mut seen = Vec::with_capacity(rings.len());
    for ring in rings {
        let mut side = None;
        let mut flat = Vec::with_capacity(ring.len());
        for &p in ring {
            let read = surface.chart_point(p, band);
            let read = read.map_err(|_| OuternessRefusal::NotOnChart)?;
            let up = (p - apex).dot(axis);
            if !read.singular && *side.get_or_insert(up > 0.0) != (up > 0.0) {
                return Err(OuternessRefusal::NotOnChart);
            }
            flat.push(p - axis * up);
        }
        if let Some(side) = side
            && *nappe.get_or_insert(side) != side
        {
            return Err(OuternessRefusal::NoUniqueOuter);
        }
        seen.push(flat);
    }
    let plane = Surface::Plane {
        frame: cone.held_frame().with_origin(apex),
    };
    let outer = infer_outer(&plane, &seen, file)?;
    // A winding that does not read is taken as one: two samples over a quarter
    // turn apart have the apex within half the line between them.
    let winds = |ring: &[Point3<f64>]| {
        !image(surface, ring, band).is_ok_and(|image| image.winding == (0, 0))
    };
    if (0..rings.len()).any(|i| i != outer && winds(&rings[i])) {
        return Err(OuternessRefusal::SeamDependent);
    }
    Ok(outer)
}

/// Which of `rings` is the outer bound (module docs' rule). `rings`
/// holds each bound's 3-D samples in traversal order, read into the
/// chart at the file's band, where each containment is decided.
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
    rings: &[Vec<Point3<f64>>],
    file: FileBand,
) -> Result<usize, OuternessRefusal> {
    // Outerness is inferred in the chart, and neither spline kind has
    // the closed-form inverse this needs.
    if !geom_brep::is_analytic(surface) {
        return Err(OuternessRefusal::UnsupportedChart);
    }
    let periods = periodic(surface);
    let mut charted = Vec::with_capacity(rings.len());
    let mut floor = f64::INFINITY;
    for ring in rings {
        let Image { poly, winding } = image(surface, ring, file.band())?;
        if winding != (0, 0) {
            return Err(OuternessRefusal::SeamDependent);
        }
        floor = min_bound(floor, metric_floor(surface, &poly));
        let area = signed_area(&poly);
        charted.push((poly, area));
    }
    if !(floor.is_finite() && floor > 0.0) {
        return Err(OuternessRefusal::NotOnChart);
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
        let (candidate, area) = &charted[i];
        let mut contains_all = true;
        for (j, (other, other_area)) in charted.iter().enumerate() {
            if i == j {
                continue;
            }
            let probe = other.first().copied().ok_or(OuternessRefusal::NotOnChart)?;
            let probes = lifts(probe, candidate, periods);
            // The probe's chart distance from the candidate's boundary,
            // carried into metres by the chart's least local metric: a
            // ring that reads Zero touches the other, and one in band
            // leaves containment undecided.
            let gap = probes
                .iter()
                .map(|&p| boundary_distance(candidate, p))
                .fold(f64::INFINITY, min_bound)
                * floor;
            match file.read(Reading::RingContainment, gap) {
                Read::Apart => {}
                Read::Zero => return Err(OuternessRefusal::RingsTouch(gap)),
                Read::InBand => return Err(OuternessRefusal::UndecidableAtEps(gap)),
            }
            near |= probes.iter().any(|&p| beside_a_side(surface, candidate, p));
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
    outer.ok_or(against(OuternessRefusal::NoUniqueOuter, near))
}

/// Whether the only bound `ring` of a torus face of `same_sense` `sense`
/// turns as a hole in it does, so that the face is what lies outside the
/// ring ([`OuternessRefusal::RoundTheTorus`]). A ring that winds, or whose
/// chart image does not read, is not said to.
pub(crate) fn outside_the_ring(
    surface: &Surface<f64>,
    sense: bool,
    ring: &[Point3<f64>],
    file: FileBand,
) -> bool {
    matches!(surface, Surface::Torus { .. })
        && image(surface, ring, file.band()).is_ok_and(|Image { poly, winding }| {
            let area = signed_area(&poly);
            winding == (0, 0) && if sense { area < 0.0 } else { area > 0.0 }
        })
}

/// The copies of the chart point `p`, whole periods apart, that lie
/// within a period of `poly`'s box: the one point of the surface, at
/// every place the lifted polygon could hold it or pass near it.
fn lifts(p: Point2<f64>, poly: &[Point2<f64>], (per_u, per_v): (bool, bool)) -> Vec<Point2<f64>> {
    let period = geom_core::period::Period::<f64>::angle();
    let turn = period.length();
    let along = |x: f64, periodic: bool, at: fn(&Point2<f64>) -> f64| -> Vec<f64> {
        if !periodic {
            return vec![x];
        }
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

/// `next` moved into the branch continuous with `prev`, or the seam
/// refusal when the lifted step still exceeds a quarter turn (the sampling is
/// then too coarse to tell a wrap from a jump — an honest refusal, not
/// a guessed branch).
fn unwrap(prev: f64, next: f64) -> Result<f64, OuternessRefusal> {
    let lifted = geom_core::period::Period::<f64>::angle().near(next, prev);
    if (lifted - prev).abs() > core::f64::consts::FRAC_PI_2 {
        return Err(OuternessRefusal::SeamDependent);
    }
    Ok(lifted)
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

/// Whether `p` stands within half the length of a side of `poly` from that
/// side, in the surface's metric at `p`: where the boundary the side stands
/// for may pass on `p`'s other side. A boundary arc no longer than √2 times
/// its side stays within that of it. That an arc between two samples is no
/// longer is assumed and not read: sixteen to an edge, a conic's is, and a
/// spline that doubles back between two is not. Where it fails, a refusal
/// here reads as decided that is not, and what it would let pass the
/// at-rest gate reads whole.
fn beside_a_side(surface: &Surface<f64>, poly: &[Point2<f64>], p: Point2<f64>) -> bool {
    let jet = surface.jet(p.x, p.y);
    let metres = |q: Point2<f64>| Point2::new(q.x * jet.du.norm(), q.y * jet.dv.norm());
    let p = metres(p);
    (0..poly.len()).any(|i| {
        let side = [metres(poly[i]), metres(poly[(i + 1) % poly.len()])];
        boundary_distance(&side, p) <= 0.5 * (side[1] - side[0]).norm()
    })
}

/// The distance from `p` to the closed polygon's boundary (chart
/// units) — what the interpretation budget is spent against.
fn boundary_distance(poly: &[Point2<f64>], p: Point2<f64>) -> f64 {
    let mut best = f64::INFINITY;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let ab = b - a;
        // An edge of no length is its one point: `Line2` needs a
        // nonzero direction.
        let gap = if ab.norm_squared() > 0.0 {
            geom_core::Line2 { origin: a, dir: ab }.distance_within(p, (0.0, 1.0))
        } else {
            (p - a).norm()
        };
        best = min_bound(best, gap);
    }
    best
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{infer_outer, uv_of};
    use crate::interpret::file_band;

    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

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
    use super::{OuternessRefusal, infer_outer};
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
        let text = refusal.refused(7, file).render();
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

    #[test]
    fn review_six_refusals_fire() {
        // 1. UnsupportedChart is nurbs-only: skipped (no nurbs ctor here);
        //    entities.rs routes nurbs faces elsewhere.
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
        // 6. NotOnChart: a ring sample AT the sphere pole.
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
            Err(OuternessRefusal::NotOnChart),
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
        use super::{OuternessRefusal, outer_along_the_axis};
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
        let read = |rings: &[Vec<Point3<f64>>]| outer_along_the_axis(&cone, rings, file);

        let (a, b) = (half.clone(), hole(0.5, 1.0));
        let chart = super::infer_outer(&cone, &[a.clone(), b.clone()], file);
        assert_eq!(chart, Err(OuternessRefusal::NotOnChart), "the chart's");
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
                OuternessRefusal::NotOnChart,
            ),
        ] {
            assert_eq!(read(&rings), Err(want), "{what}");
        }
    }
}
