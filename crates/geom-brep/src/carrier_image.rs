//! **The image of a carrier on a spline wall** (C2): one function of the
//! carrier, the wall and the band, which reads nothing about the edge's
//! other surface. The trace's certificate, the pcurve mint and the
//! at-rest certificate all call [`carrier_image`], so the same carrier on
//! the same wall has the same image wherever it is asked for, and a
//! stored pcurve is that value remembered.
//!
//! The image is the wall's **foot path** of the carrier, interpolated on
//! the carrier's own knots:
//!
//! - **The chain.** A spline carrier's knot vector, its node grading
//!   included, at the carrier's degree and no lower than
//!   [`IMAGE_DEGREE`]; a knot of a lower-degree carrier keeps its
//!   continuity; a periodic spline's knots are its clamped view's over
//!   the span, the net the edge certificate reads. A closed form (a
//!   line, a conic, a spiric) has no knots, and its chain is
//!   [`CLOSED_FORM_SPANS`] uniform spans of its interval.
//! - **The feet.** One at each Greville abscissa of the chain, so the
//!   interpolant is on the chain's knots exactly. They are the points
//!   of one path, and nothing is stored or passed in to pick it.
//! - **The entry.** The path is entered at the middle of the carrier's
//!   span ([`ENTRY`], a function of the span alone): the wall's one
//!   chart point within the band of the carrier there, by `geom`'s
//!   all-answers inversion (`NurbsSurface::invert_within`), which
//!   discards a cell of the wall only where its control hull is farther
//!   than the band. No point refuses as the carrier off the wall there
//!   ([`ImageRefusal::OffWall`]); several farther apart than the band
//!   refuse as an ambiguous branch ([`ImageRefusal::AmbiguousBranch`]).
//! - **Continuation.** From the entry the path is followed both ways,
//!   each foot the projection's from the last ([`follow`],
//!   `NurbsSurface::project_from_seed`), never the wall's nearest point
//!   found afresh. Every foot stands within the band of the carrier,
//!   decided as limb 1 decides a foot
//!   ([`crate::ssi::certify::off_wall`]), or the step halves; a path
//!   that still leaves the band is the carrier off the wall there. So
//!   the path stays on the sheet of a folded wall it was entered on,
//!   and reaches a closed wall's seam from the side it came by.
//! - **A seam.** A carrier that crosses a side the wall closes across,
//!   mid-span, continues in the chart's cover. That is not built: the
//!   projection is clamped to the wall's rectangle and limb 3's boxes
//!   are cut to it, so the crossing refuses typed
//!   ([`ImageRefusal::ClosedSide`]), told apart from a carrier leaving
//!   the wall across an open side
//!   (`work/sectarms/a-wall-image-does-not-cross-a-closed-side-in-the-cover.md`).
//!   An arc that ends on a seam, or starts on one, is imaged from the
//!   side it runs on.
//! - **The miss.** Midway between each pair of feet the image is read
//!   against the path: the distance on the wall between the image's
//!   point and the path's own foot there, continued from the foot
//!   before it ([`miss`]), never a foot searched for from the image.
//!   The carrier's own standoff from the wall is no part of it. A chain
//!   whose every reading is within [`IMAGE_MISS`] of the band's zero is
//!   the image. Otherwise each
//!   knot span holding a larger one takes a knot at its middle, or,
//!   where the path crosses a knot line of the wall there across which
//!   the wall is less smooth than the image, a break at the crossing,
//!   whose foot is put on the line so each span beside it lies in one
//!   cell of the wall ([`crossing`]). The break is the knot at the
//!   image's degree (C⁰), whatever the wall's continuity across the
//!   line: only a knot of full multiplicity has a control point at the
//!   knot, which is what puts the image's point there on the line to
//!   the bit. The feet are followed again, at most [`IMAGE_ROUNDS`]
//!   times. Past that cap the function refuses, on the last round's
//!   reading in limb 2's words ([`ImageRefusal::Miss`]): a sampled
//!   reading, not a bound.
//!
//! Everything here is the `f64` structure lane (C6): the feet, the
//! knots and the miss are read at the middles of the caller's scalar's
//! brackets. The carrier and the wall are still evaluated at that
//! scalar, so the image is one per scalar: at `f64` and at `Interval`
//! the middles differ in the last places, and an image can take a knot
//! at one that it does not at the other. The image is
//! evidence, and what makes it sound is that its consumer bounds
//! `sup_t |S(P(t)) − C(t)|` over the whole span.

use geom::{Curve3, NurbsCurve2, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Decide, Point2, Point3, Vec3};

use crate::edge_nurbs::CarrierDomainRefusal;

/// The image's least degree. A carrier of a higher degree is imaged at
/// its own.
pub(crate) const IMAGE_DEGREE: usize = 3;

/// The spans of a carrier that has no knots (a line, a conic, a spiric):
/// its chain before any miss asks for more (D9).
pub(crate) const CLOSED_FORM_SPANS: usize = 8;

/// The share of `band.zero()` a chain's miss of the foot path, read
/// midway between its feet, must fall within: the certificate's hull
/// reads the miss between those midpoints too, and over-reads it.
pub(crate) const IMAGE_MISS: f64 = 1.0 / 16.0;

/// The most rounds of knot insertion (D9). Each halves the spans that
/// miss, so the last round's are `2⁻²⁴` of the chain's.
pub(crate) const IMAGE_ROUNDS: usize = 24;

/// The most knots an image holds past its chain's (D9).
pub(crate) const IMAGE_KNOTS: usize = 4096;

/// The unit fraction of the carrier's span the foot path is entered at
/// (D9): its middle, a function of the span alone, never of an edge's
/// interval within a longer carrier.
const ENTRY: f64 = 0.5;

/// How deep a step of the foot path is halved where the projection does
/// not settle from the last foot ([`follow`], D9).
const FOLLOW_HALVINGS: u32 = 16;

/// How many halvings place a path's crossing of a wall's knot line
/// ([`crossing`]): to `f64`'s resolution of the unit interval (D9).
const CROSSING_HALVINGS: u32 = 60;

/// How near a chain's knot, on the unit interval, a break of the path
/// is that knot's ([`crossing`]).
const CREASE_SNAP: f64 = 1e-13;

/// What a lane says of a carrier with no one path on the wall
/// ([`ImageRefusal::AmbiguousBranch`]).
pub(crate) const AMBIGUOUS_BRANCH: &str = "the wall has several points within the tolerance of the carrier, farther apart than the tolerance (sheets of the wall too close to tell apart), so the carrier has no one image on it";

/// What a lane says of a carrier that crosses a closed side
/// ([`ImageRefusal::ClosedSide`]).
pub(crate) const CLOSED_SIDE: &str = "the carrier crosses a side of the wall's chart that the wall closes across (a seam), and an image across a seam is not built yet";

/// Why a carrier has no image on a wall.
#[derive(Debug)]
pub(crate) enum ImageRefusal {
    /// The carrier's interval is not one the knot door accepts.
    CarrierDomain(CarrierDomainRefusal),
    /// The foot path could not be read at the carrier's parameter `t`:
    /// the projection did not settle there at any halving of the step,
    /// or, at the entry, the inversion left a cell of the wall
    /// unsettled. A foot that settles off the carrier past the band is
    /// not this: it is [`Self::OffWall`], or [`Self::ClosedSide`] on a
    /// side the wall closes across.
    Foot {
        /// The parameter the path stopped short of.
        t: f64,
        /// The chain's foot it stopped short of.
        node: u32,
        /// `|S − P|` at the last iterate (NaN when poisoned or never
        /// read).
        last_distance: f64,
    },
    /// The carrier stands off the wall past the band at the parameter
    /// `t`: no point of the wall is within the band of it there, or the
    /// path's own foot there is farther than the band. The reading is
    /// limb 1's of that foot ([`crate::ssi::certify::off_wall`]), the
    /// distance its margin.
    OffWall {
        /// The parameter nearest the entry where the path left the band.
        t: f64,
        /// The distance there, as limb 1 decides it.
        read: crate::ssi::SsiError,
        /// The largest distance the path read between the carrier and a
        /// foot past the band, in metres: at `t`, where the path stops
        /// as soon as it is past the band, or at a later node of `all`.
        distance: f64,
        /// Every parameter the path was read at whose foot stood off
        /// the carrier past the band, `t` among them: where a caller
        /// that can refine the carrier refines it.
        all: Vec<f64>,
    },
    /// Several points of the wall lie within the band of the carrier at
    /// the parameter `t`, farther apart than the band: sheets of the
    /// wall the band does not tell apart, and no one path.
    AmbiguousBranch {
        /// The parameter.
        t: f64,
        /// The largest distance between two of them, in metres.
        apart: f64,
    },
    /// The carrier crosses a side of the wall's chart that the wall
    /// closes across (a seam) at the parameter `t`: its path continues
    /// in the chart's cover, which the image does not yet follow
    /// (`work/sectarms/a-wall-image-does-not-cross-a-closed-side-in-the-cover.md`).
    /// A carrier that leaves the wall across an open side is
    /// [`Self::OffWall`].
    ClosedSide {
        /// The parameter.
        t: f64,
    },
    /// The interpolation through the feet refused.
    Fit,
    /// The image still missed the carrier's foot path at the cap. The
    /// refusal is in limb 2's words
    /// ([`crate::ssi::certify::image_miss`]) and carries the largest
    /// miss the last round sampled midway between its feet: a sampled
    /// reading, not a bound on the image's miss, and not a verdict of
    /// the certificate's limb 2, which was never run.
    Miss(crate::ssi::SsiError),
}

/// **A lane's vocabulary for an image's refusal**: the seven words every
/// reader of the image states, each handed all the refusal carries.
/// [`ImageRefusal::into_lane`] is the one conversion; a lane that drops
/// a datum does so here, where its word is written.
pub(crate) trait ImageLane: Sized {
    /// The carrier's interval is not one the knot door accepts.
    fn carrier_domain(refusal: CarrierDomainRefusal) -> Self;
    /// The foot path stopped short of the carrier's parameter `t`, at
    /// the chain's foot `node`.
    fn foot(t: f64, node: u32, last_distance: f64) -> Self;
    /// The carrier stands off the wall past the band at `t`: limb 1's
    /// reading of the foot there.
    fn off_wall(t: f64, read: crate::ssi::SsiError) -> Self;
    // (The distance in metres and the other parameters off the wall are
    // the trace's, which reads the refusal itself:
    // `ssi::certify::located_image_refusal`.)
    /// Several points of the wall within the band of the carrier at `t`,
    /// `apart` metres from one another.
    fn ambiguous_branch(t: f64, apart: f64) -> Self;
    /// The carrier crosses a closed side of the wall's chart at `t`.
    fn closed_side(t: f64) -> Self;
    /// The interpolation through the feet refused.
    fn fit() -> Self;
    /// The image missed past the cap: the sampled reading, in limb 2's
    /// words.
    fn miss(read: crate::ssi::SsiError) -> Self;
}

impl ImageRefusal {
    /// This refusal in a lane's vocabulary ([`ImageLane`]): the trace's,
    /// the mint's and rest's are all read through this one match.
    pub(crate) fn into_lane<E: ImageLane>(self) -> E {
        match self {
            Self::CarrierDomain(refusal) => E::carrier_domain(refusal),
            Self::Foot {
                t,
                node,
                last_distance,
            } => E::foot(t, node, last_distance),
            Self::OffWall { t, read, .. } => E::off_wall(t, read),
            Self::AmbiguousBranch { t, apart } => E::ambiguous_branch(t, apart),
            Self::ClosedSide { t } => E::closed_side(t),
            Self::Fit => E::fit(),
            Self::Miss(read) => E::miss(read),
        }
    }
}

/// A carrier read for its image: the evaluator, the `f64` span and its
/// ends as the carrier holds them ([`crate::carrier_net::carrier_span`]).
struct Read<'a, T: geom_core::Real> {
    eval: &'a dyn Fn(T) -> Point3<T>,
    domain: (f64, f64),
    ends: (T, T),
}

impl<T: geom_core::Real> Read<'_, T> {
    /// The carrier's point at the unit fraction `at` of its span, the
    /// ends read where the carrier holds them.
    fn point(&self, at: f64) -> Point3<T> {
        let (t0, t1) = self.domain;
        (self.eval)(if at <= 0.0 {
            self.ends.0
        } else if at >= 1.0 {
            self.ends.1
        } else {
            T::from_computed(t0 + (t1 - t0) * at)
        })
    }
}

/// A foot of the path: the unit fraction of the carrier's span, the
/// wall's chart point there, and the carrier's distance from it.
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: f64,
    uv: Point2<f64>,
    standoff: f64,
}

/// A settled foot: its chart point, the wall's point there, and the
/// carrier's distance from it.
type Settled<T> = (Point2<f64>, Point3<T>, f64);

/// How many ulps of a wall point's largest coordinate a length there is
/// resolved to ([`resolution`]): a foot whose tangential offset is under
/// it is settled ([`settle`]), and a miss under it asks no knot
/// ([`miss`]). A rounding charge, owed a re-posing
/// (`work/sectarms/the-wall-images-foot-resolution-counts-ulps-at-the-walls-point.md`):
/// the projection's own thresholds are absolute, and settle no foot that
/// stands off a wall hundreds of metres from the origin.
const RESOLUTION_ULPS: f64 = 64.0;

/// The length `f64` resolves at the wall point `p`
/// ([`RESOLUTION_ULPS`]).
fn resolution<T: Decide + Bounds>(p: Point3<T>) -> f64 {
    RESOLUTION_ULPS * f64::EPSILON * mid(p.x).abs().max(mid(p.y).abs()).max(mid(p.z).abs())
}

/// **The wall's foot of `p` from the seed `(u, v)`**: Newton's
/// ([`NurbsSurface::project_from_seed`]). Where Newton's own acceptance
/// is not met, its last iterate stands as the foot if both its
/// tangential offsets from the nearest point, `|S_u · r| / |S_u|` and
/// `v`'s, are within [`RESOLUTION_ULPS`] ulps of the wall point's
/// largest coordinate.
///
/// # Errors
///
/// The last distance read, where the last iterate is no such foot.
fn settle<T>(wall: &NurbsSurface<T>, p: Point3<T>, (u, v): (f64, f64)) -> Result<Settled<T>, f64>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    match wall.project_from_seed(p, u, v) {
        Ok(proj) => Ok((Point2::new(proj.u, proj.v), proj.foot, mid(proj.distance))),
        Err(e) => {
            let jet = wall.ders(T::from_computed(e.last_u), T::from_computed(e.last_v));
            let floor = resolution(jet.point);
            let (su, sv) = (mid3(jet.du).norm(), mid3(jet.dv).norm());
            let settled = e.last_orthogonality_u <= floor * su
                && e.last_orthogonality_v <= floor * sv
                && e.last_distance.is_finite();
            if settled {
                Ok((Point2::new(e.last_u, e.last_v), jet.point, e.last_distance))
            } else {
                Err(e.last_distance)
            }
        }
    }
}

fn mid<T: Decide + Bounds>(x: T) -> f64 {
    geom::mid_param(x.lo(), x.hi())
}

fn mid3<T: Decide + Bounds>(v: Vec3<T>) -> Vec3<f64> {
    Vec3::new(mid(v.x), mid(v.y), mid(v.z))
}

/// **The image of `carrier` on `wall`** (module docs), on the carrier's
/// certificate span ([`crate::carrier_net::carrier_span`]).
///
/// # Errors
///
/// [`ImageRefusal`].
pub(crate) fn carrier_image<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<NurbsCurve2<T>, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let (image, (t0, t1)) = on_unit(carrier, params, wall, band)?;
    crate::edge_nurbs::on_carrier_domain(&image, t0, t1).map_err(|e| domain_refusal(t0, t1, &e))
}

/// **The images of `carrier` on two walls**, each [`carrier_image`]'s
/// and then written on the union of the two's knots (evaluation-invariant
/// in ℝ), so the two-chart tube reads them span for span.
///
/// # Errors
///
/// [`ImageRefusal`], the first wall's first.
pub(crate) fn carrier_images<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    (a, b): (&NurbsSurface<T>, &NurbsSurface<T>),
    band: Band,
) -> Result<(NurbsCurve2<T>, NurbsCurve2<T>), ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let (pa, (t0, t1)) = on_unit(carrier, params, a, band)?;
    let (pb, _) = on_unit(carrier, params, b, band)?;
    let both = NurbsCurve2::refine_to_union([&pa, &pb]).map_err(|_| ImageRefusal::Fit)?;
    let [pa, pb] = <[_; 2]>::try_from(both).map_err(|_| ImageRefusal::Fit)?;
    let lift = |p| {
        crate::edge_nurbs::on_carrier_domain(&p, t0, t1).map_err(|e| domain_refusal(t0, t1, &e))
    };
    Ok((lift(pa)?, lift(pb)?))
}

fn domain_refusal(t0: f64, t1: f64, e: &geom_core::spline::SplineError) -> ImageRefusal {
    ImageRefusal::CarrierDomain(CarrierDomainRefusal::of(t0, t1, e))
}

/// The image on the unit interval, in `f64`, and the carrier's span it
/// is re-expressed on.
fn on_unit<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<(NurbsCurve2<f64>, (f64, f64)), ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let (domain, ends) = crate::carrier_net::carrier_span(carrier, params);
    let (t0, t1) = domain;
    // The domain door, asked before any foot: a width that overflows
    // would otherwise reach the path as NaN parameters and refuse as a
    // foot, hiding the carrier's own fault behind the projection's.
    KnotVector::unit_segment(core::num::NonZeroUsize::MIN)
        .on_domain(t0, t1)
        .map_err(|e| domain_refusal(t0, t1, &e))?;
    let eval = |t| carrier.eval(t);
    let read = Read {
        eval: &eval,
        domain,
        ends,
    };
    let degree = chain_degree(carrier);
    let mut chain = chain(carrier, params, domain).ok_or(ImageRefusal::Fit)?;
    let chain_knots = chain.len();
    let tol = IMAGE_MISS * band.zero();
    let lines = knot_lines(wall, degree);
    // The path's entry: the wall's one point within the band of the
    // carrier at the middle of its span, read once the span has passed
    // the domain door below.
    let mut first: Option<Foot> = None;
    // The crossings of the wall's knot lines the chain holds a knot at:
    // the unit fraction, the line's axis and its value.
    let mut on_line: Vec<(f64, usize, f64)> = Vec::new();
    for round in 0..=IMAGE_ROUNDS {
        let knots = KnotVector::clamped(chain.clone(), degree).map_err(|_| ImageRefusal::Fit)?;
        // The chain on the carrier's own span, before any foot is read
        // at its parameters: knots that collide there are the span's
        // fault, not the path's.
        let n = knots.control_count();
        NurbsCurve2::new(knots.clone(), vec![Point2::new(0.0, 0.0); n], vec![1.0; n])
            .and_then(|flat| flat.on_domain(t0, t1))
            .map_err(|e| domain_refusal(t0, t1, &e))?;
        let nodes = greville(&chain, degree);
        let first = match first {
            Some(first) => first,
            None => *first.insert(entry(&read, wall, band)?),
        };
        let mut feet = path(&read, wall, &nodes, first, band)?;
        // A foot at a crossing of a wall's knot line lies on the line:
        // the spans either side of it each end in their own cell.
        for foot in &mut feet {
            if let Some(&(_, axis, k)) = on_line.iter().find(|(at, ..)| *at == foot.at) {
                foot.uv = if axis == 0 {
                    Point2::new(k, foot.uv.y)
                } else {
                    Point2::new(foot.uv.x, k)
                };
            }
        }
        let collocation = geom::Collocation::on(&nodes, knots).map_err(|_| ImageRefusal::Fit)?;
        let uv: Vec<Point2<f64>> = feet.iter().map(|f| f.uv).collect();
        let image =
            NurbsCurve2::<f64>::interpolate_on(&uv, &collocation).map_err(|_| ImageRefusal::Fit)?;
        // The image lies in the wall's rectangle: a control point the
        // interpolation puts past a side is put on it. Its feet lie
        // inside, so where its net does it is inside whole, and what the
        // move costs is read with the rest of its miss below.
        let [ud, vd] = rectangle(wall);
        let image = image.map_points(|p| Point2::new(p.x.clamp(ud.0, ud.1), p.y.clamp(vd.0, vd.1)));
        // The spans that miss, by the knot each takes (at its middle, or
        // on a line of the wall the path crosses in it), and the largest
        // miss read.
        let (mut add, mut creases, mut worst) = (Vec::new(), Vec::new(), 0.0_f64);
        for (i, pair) in feet.windows(2).enumerate() {
            let at = 0.5 * (pair[0].at + pair[1].at);
            #[allow(clippy::cast_possible_truncation)]
            let miss = miss(
                &read,
                wall,
                band,
                (pair[0], at, i as u32 + 1),
                image.eval(at),
            )?;
            if miss <= tol {
                continue;
            }
            worst = worst.max(miss);
            match crossing(&read, wall, (&lines, degree), (pair[0], pair[1]), band) {
                Some(crease) => creases.push(crease),
                None => add.extend(span_middle(&chain, at)),
            }
        }
            eprintln!(
                "ROUND {round} knots={} worst={worst:e} tol={tol:e} add={} creases={}",
                chain.len(),
                add.len(),
                creases.len()
            );
        }
        if worst == 0.0 {
            return Ok((image, domain));
        }
        add.sort_by(f64::total_cmp);
        add.dedup();
        // A crease's knot at the image's degree, a C⁰ break whatever the
        // wall's continuity across the line (`KnotLine`): the knot's own
        // control point is what stands on the line. Less what the chain
        // holds of it.
        for (k, multiplicity, axis, line) in creases {
            // A break found again beside the knot it already has is that
            // knot's: two knots a rounding apart solve no collocation.
            let k = chain
                .iter()
                .copied()
                .find(|x| (x - k).abs() <= CREASE_SNAP)
                .unwrap_or(k);
            if !(k > 0.0 && k < 1.0) {
                continue;
            }
            add.retain(|x| (x - k).abs() > CREASE_SNAP);
            on_line.push((k, axis, line));
            let held =
                chain.iter().filter(|x| **x == k).count() + add.iter().filter(|x| **x == k).count();
            add.extend(core::iter::repeat_n(k, multiplicity.saturating_sub(held)));
        }
        if add.is_empty()
            || round == IMAGE_ROUNDS
            || chain.len() + add.len() > chain_knots + IMAGE_KNOTS
        {
            // At the cap the image is refused whatever the miss reads, in
            // limb 2's words, on the last round's sampled miss.
            return Err(ImageRefusal::Miss(crate::ssi::certify::image_miss::<T>(
                worst, band,
            )));
        }
        chain.extend(add);
        chain.sort_by(f64::total_cmp);
    }
    unreachable!("the last round returns")
}

/// A line of the wall's chart across which the wall is less smooth than
/// the image: the chart axis it is constant on (`0` for `u`), its value,
/// and the multiplicity a knot of the image takes there, its degree: a
/// break, so a foot of the path stands on the line itself and each span
/// beside it lies in one cell of the wall.
type KnotLine = (usize, f64, usize);

/// The wall's interior knot lines whose continuity, `C^(p−m)` at a knot
/// of multiplicity `m` in a degree-`p` direction, is below the image's
/// `C^(degree−1)`: the foot path is only as smooth as the wall across
/// one, and an image smoother than that misses it by its kink.
fn knot_lines<T: Decide + Bounds>(wall: &NurbsSurface<T>, degree: usize) -> Vec<KnotLine> {
    [wall.knot_values_u(), wall.knot_values_v()]
        .into_iter()
        .enumerate()
        .flat_map(|(axis, knots)| {
            let p = knots.degree();
            interior(knots).into_iter().filter_map(move |(k, m)| {
                let continuity = p.saturating_sub(m);
                (continuity + 1 < degree).then_some((axis, k, degree))
            })
        })
        .collect()
}

/// A held knot vector's interior runs, each value at its bracket's
/// middle with its multiplicity: structure the image's chain and breaks
/// are placed by.
fn interior<T: Decide + Bounds>(knots: &geom_core::spline::Knots<T>) -> Vec<(f64, usize)> {
    let runs: Vec<(f64, usize)> = knots.runs().map(|(k, m)| (mid(k), m)).collect();
    runs.get(1..runs.len().saturating_sub(1))
        .unwrap_or(&[])
        .to_vec()
}

/// The wall's knot rectangle, `u`'s interval first, each end at its
/// bracket's middle.
fn rectangle<T: Decide + Bounds>(wall: &NurbsSurface<T>) -> [(f64, f64); 2] {
    [wall.knot_values_u(), wall.knot_values_v()].map(|knots| {
        let (lo, hi) = knots.domain();
        (mid(lo), mid(hi))
    })
}

/// **Where the path crosses a line of the wall between two feet**: the
/// unit fraction of the crossing, found by halving the way between the
/// feet [`CROSSING_HALVINGS`] times with the path followed to each
/// middle, with the line's multiplicity, axis and value. `None` where the feet lie on
/// one side of every line, or a middle's foot is not reached. A foot on
/// a line, its neighbour off it, is the crossing itself. A side of the
/// wall's rectangle is read first, where one foot has landed on it and
/// the other has not: a break at the landing, at the image's degree. Of
/// two lines crossed, the first listed.
fn crossing<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    (lines, degree): (&[KnotLine], usize),
    (a, b): (Foot, Foot),
    band: Band,
) -> Option<(f64, usize, usize, f64)>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let along = |f: &Foot, axis: usize| if axis == 0 { f.uv.x } else { f.uv.y };
    // A side of the wall's rectangle one foot lies on and the other does
    // not: the path of a carrier standing off the wall runs along the
    // side from where its foot first lands on it, and bends there. The
    // landing is found between the two.
    for (axis, (lo, hi)) in rectangle(wall).into_iter().enumerate() {
        for side in [lo, hi] {
            let (on_a, on_b) = (along(&a, axis) == side, along(&b, axis) == side);
            if on_a == on_b {
                continue;
            }
            let (mut inside, mut landed) = if on_a { (b, a) } else { (a, b) };
            for _ in 0..CROSSING_HALVINGS {
                let at = 0.5 * (inside.at + landed.at);
                let between =
                    (inside.at < at && at < landed.at) || (landed.at < at && at < inside.at);
                if !between {
                    break;
                }
                let foot = follow(read, wall, inside, at, band, FOLLOW_HALVINGS).ok()?;
                if along(&foot, axis) == side {
                    landed = foot;
                } else {
                    inside = foot;
                }
            }
            return Some((landed.at, degree, axis, side));
        }
    }
    // A line the two feet lie on either side of, or one of them lies on
    // and the other does not: the path's kink is then at that foot.
    let &(axis, k, multiplicity) = lines.iter().find(|(axis, k, _)| {
        let (da, db) = (along(&a, *axis) - k, along(&b, *axis) - k);
        da * db < 0.0 || ((da == 0.0) != (db == 0.0))
    })?;
    for foot in [&a, &b] {
        if along(foot, axis) == k {
            return Some((foot.at, multiplicity, axis, k));
        }
    }
    let start = along(&a, axis) > k;
    let (mut near, mut far) = (a, b);
    for _ in 0..CROSSING_HALVINGS {
        let at = 0.5 * (near.at + far.at);
        if !(near.at < at && at < far.at) {
            break;
        }
        let foot = follow(read, wall, near, at, band, FOLLOW_HALVINGS).ok()?;
        if (along(&foot, axis) > k) == start {
            near = foot;
        } else {
            far = foot;
        }
    }
    Some((far.at, multiplicity, axis, k))
}

/// The degree a carrier is imaged at.
fn chain_degree<T: geom_core::Real>(carrier: &Curve3<T>) -> usize {
    match carrier {
        Curve3::Nurbs(net) => net.degree().max(IMAGE_DEGREE),
        // A periodic carrier is a cubic, as its clamped view is.
        _ => IMAGE_DEGREE,
    }
}

/// The chain's clamped knots on the unit interval: a spline's own (a
/// periodic spline's clamped view's over the span), each interior knot
/// at the multiplicity that keeps its continuity at the image's degree,
/// and a closed form's uniform spans. `None` where a spline's domain has
/// no width or a periodic one has no view over the span.
fn chain<T>(carrier: &Curve3<T>, params: (T, T), (t0, t1): (f64, f64)) -> Option<Vec<f64>>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let degree = chain_degree(carrier);
    let mut knots = vec![0.0; degree + 1];
    // A spline's net over the span: a clamped spline's own, a periodic
    // one's clamped view, which the edge certificate reads too.
    match carrier.clamped_net(params) {
        Some(net) => {
            let net = net.ok()?;
            let width = t1 - t0;
            if width.is_nan() || width <= 0.0 {
                return None;
            }
            let raise = degree.checked_sub(net.degree())?;
            for (k, m) in interior(net.knot_values()) {
                let at = (k - t0) / width;
                if at > 0.0 && at < 1.0 {
                    knots.extend(core::iter::repeat_n(at, (m + raise).min(degree)));
                }
            }
        }
        None => {
            #[allow(clippy::cast_precision_loss)]
            knots.extend((1..CLOSED_FORM_SPANS).map(|i| i as f64 / CLOSED_FORM_SPANS as f64));
        }
    }
    knots.extend(core::iter::repeat_n(1.0, degree + 1));
    Some(knots)
}

/// The Greville abscissae of a clamped knot list: one per control point,
/// the first and last the domain's ends exactly, and a knot of full
/// multiplicity exactly itself.
fn greville(knots: &[f64], degree: usize) -> Vec<f64> {
    let n = knots.len() - degree - 1;
    (0..n)
        .map(|j| {
            if j == 0 {
                return 0.0;
            }
            if j == n - 1 {
                return 1.0;
            }
            let window = &knots[j + 1..=j + degree];
            // A knot of full multiplicity is its own abscissa, to the
            // bit: the mean of equal doubles need not be that double.
            if window.iter().all(|k| *k == window[0]) {
                return window[0];
            }
            #[allow(clippy::cast_precision_loss)]
            let at = window.iter().sum::<f64>() / degree as f64;
            at
        })
        .collect()
}

/// The middle of the chain's knot span holding `at`, where that span is
/// wide enough to hold a knot strictly inside it.
fn span_middle(knots: &[f64], at: f64) -> Option<f64> {
    let hi = knots.partition_point(|k| *k <= at).min(knots.len() - 1);
    let (a, b) = (knots[hi.checked_sub(1)?], knots[hi]);
    let k = 0.5 * (a + b);
    (a < k && k < b).then_some(k)
}

/// **The image's miss of the foot path** at the unit fraction `at`,
/// short of the chain's foot `node`, where the image reads the chart
/// point `p`: the distance on the wall between the wall's point at `p`
/// and the path's own foot there, continued from the path's foot `near`
/// ([`follow`]), never a foot searched for from the image's point. Zero
/// where that is under [`resolution`]. Poison reads `+∞`.
///
/// # Errors
///
/// The path's refusal where it is not followed to `at` ([`stopped`]).
fn miss<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    band: Band,
    (near, at, node): (Foot, f64, u32),
    p: Point2<f64>,
) -> Result<f64, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let foot = follow(read, wall, near, at, band, FOLLOW_HALVINGS)
        .map_err(|stop| stopped(read, wall, band, &stop, node))?;
    let on = |q: Point2<f64>| wall.eval(T::from_computed(q.x), T::from_computed(q.y));
    let here = on(p);
    let d = mid((here - on(foot.uv)).norm());
    if d.is_nan() {
        return Ok(f64::INFINITY);
    }
    // A miss the wall's own evaluation does not resolve is none.
    Ok(if d <= resolution(here) { 0.0 } else { d })
}

/// **The path's entry**: the wall's one point within the band of the
/// carrier at [`ENTRY`], by the all-answers inversion
/// (`NurbsSurface::invert_within`, within the band's far edge), so the
/// sheet is the carrier's own whatever the wall's other sheets and
/// however its chart is cut.
///
/// # Errors
///
/// [`ImageRefusal::OffWall`] where no point of the wall is that near;
/// [`ImageRefusal::AmbiguousBranch`] where several are, farther apart
/// than the band; [`ImageRefusal::ClosedSide`] where several are one
/// point of the wall (the entry is on a seam, which the path would
/// cross); [`ImageRefusal::Foot`] where the inversion settles no foot
/// and leaves a cell unsettled.
fn entry<T>(read: &Read<'_, T>, wall: &NurbsSurface<T>, band: Band) -> Result<Foot, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let p = read.point(ENTRY);
    let (t0, t1) = read.domain;
    let t = t0 + (t1 - t0) * ENTRY;
    let unsettled = |last_distance| ImageRefusal::Foot {
        t,
        node: 0,
        last_distance,
    };
    let found = wall
        .invert_within(p, band.escalate())
        .map_err(|_| unsettled(f64::NAN))?;
    // A leaf Newton did not settle from, with no foot found: nothing is
    // known. Beside a foot that was found it is read as that foot's
    // neighbourhood (a carrier point near a focal line of a tightly
    // curved wall leaves such leaves all round its foot).
    if !found.unsettled.is_empty() && found.feet.is_empty() {
        return Err(unsettled(f64::NAN));
    }
    match found.feet.as_slice() {
        [] => {
            // Nothing of the wall is within the band: the distance the
            // refusal carries is the projection's own.
            let d = wall
                .project(p)
                .map(|foot| mid(foot.distance))
                .map_err(|e| unsettled(e.last_distance))?;
            match crate::ssi::certify::off_wall::<T>(d, band) {
                Some(read) => Err(ImageRefusal::OffWall {
                    t,
                    read,
                    distance: d,
                    all: vec![t],
                }),
                None => Err(unsettled(d)),
            }
        }
        [one] => Ok(Foot {
            at: ENTRY,
            uv: Point2::new(one.u, one.v),
            standoff: mid(one.distance),
        }),
        many => {
            let apart = many
                .iter()
                .flat_map(|a| many.iter().map(move |b| mid((a.foot - b.foot).norm())))
                .fold(0.0, f64::max);
            if apart > band.zero() {
                return Err(ImageRefusal::AmbiguousBranch { t, apart });
            }
            // One point of the wall at several chart points: the two
            // sides of a seam, which the path would cross here. Where
            // none is on a side the wall closes across they are one
            // foot, read from neighbouring cells of a wall too small for
            // the chart to tell them apart, and the first stands.
            if many
                .iter()
                .any(|f| on_closed_side(wall, Point2::new(f.u, f.v), band))
            {
                return Err(ImageRefusal::ClosedSide { t });
            }
            Ok(Foot {
                at: ENTRY,
                uv: Point2::new(many[0].u, many[0].v),
                standoff: mid(many[0].distance),
            })
        }
    }
}

/// The foot path at `nodes`, by continuation from its entry, forward to
/// the nodes past it and backward to those before.
fn path<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    nodes: &[f64],
    entry: Foot,
    band: Band,
) -> Result<Vec<Foot>, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    if nodes.is_empty() {
        return Err(ImageRefusal::Fit);
    }
    let split = nodes.partition_point(|at| *at < entry.at);
    let mut feet = vec![entry; nodes.len()];
    let forward = split..nodes.len();
    let backward = (0..split).rev();
    // Where the path leaves the band it is refused, and is still read to
    // its ends from the feet past the band, so the refusal names every
    // node the carrier stands off the wall at.
    let mut off: Option<ImageRefusal> = None;
    for order in [
        Box::new(forward) as Box<dyn Iterator<Item = usize>>,
        Box::new(backward),
    ] {
        let mut last = entry;
        for i in order {
            #[allow(clippy::cast_possible_truncation)]
            let node = i as u32;
            // Past the first foot off the wall a step is not halved to
            // find where the path leaves the band again; one the
            // projection does not settle is still halved.
            let quick = if off.is_some() {
                match follow(read, wall, last, nodes[i], band, 0) {
                    Err(Stopped {
                        why: Stop::Unsettled(_),
                        ..
                    }) => None,
                    other => Some(other),
                }
            } else {
                None
            };
            let step =
                quick.unwrap_or_else(|| follow(read, wall, last, nodes[i], band, FOLLOW_HALVINGS));
            match step {
                Ok(foot) => last = foot,
                Err(stop) => {
                    let Stop::Off(_, uv, standoff) = stop.why else {
                        return Err(stopped(read, wall, band, &stop, node));
                    };
                    let (t0, t1) = read.domain;
                    let here = t0 + (t1 - t0) * nodes[i];
                    match (&mut off, stopped(read, wall, band, &stop, node)) {
                        (Some(ImageRefusal::OffWall { all, distance, .. }), _) => {
                            all.push(here);
                            *distance = distance.max(standoff);
                        }
                        (
                            None,
                            ImageRefusal::OffWall {
                                t,
                                read,
                                distance,
                                mut all,
                            },
                        ) => {
                            all.push(here);
                            off = Some(ImageRefusal::OffWall {
                                t,
                                read,
                                distance,
                                all,
                            });
                        }
                        (_, other) => return Err(other),
                    }
                    last = Foot {
                        at: nodes[i],
                        uv,
                        standoff,
                    };
                }
            }
            feet[i] = last;
        }
    }
    match off {
        Some(refusal) => Err(refusal),
        None => Ok(feet),
    }
}

/// A settled foot ([`settle`]) as a foot of the path.
fn settled<T: geom_core::Real>(at: f64, (uv, _, standoff): Settled<T>) -> Foot {
    Foot { at, uv, standoff }
}

/// Whether the wall's points at two chart points are one, within the
/// band: the two sides of a seam the wall closes across.
fn closes<T>(wall: &NurbsSurface<T>, a: Point2<f64>, b: Point2<f64>, band: Band) -> bool
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let at = |p: Point2<f64>| wall.eval(T::from_computed(p.x), T::from_computed(p.y));
    mid((at(a) - at(b)).norm()) <= band.zero()
}

/// Whether the chart point `uv` lies on a side of the wall's rectangle
/// that the wall closes across ([`closes`]).
fn on_closed_side<T>(wall: &NurbsSurface<T>, uv: Point2<f64>, band: Band) -> bool
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    rectangle(wall)
        .into_iter()
        .enumerate()
        .any(|(axis, (lo, hi))| {
            let here = if axis == 0 { uv.x } else { uv.y };
            let far = if here == lo {
                hi
            } else if here == hi {
                lo
            } else {
                return false;
            };
            let across = if axis == 0 {
                Point2::new(far, uv.y)
            } else {
                Point2::new(uv.x, far)
            };
            closes(wall, uv, across, band)
        })
}

/// Why a step of the path reached no foot ([`follow`]).
enum Stop {
    /// The projection did not settle: the last distance it read.
    Unsettled(f64),
    /// The foot it settled at stands off the carrier past the band:
    /// limb 1's reading of it, its chart point and its distance.
    Off(crate::ssi::SsiError, Point2<f64>, f64),
}

/// Where the path stopped: the unit fraction it did not reach, and why.
struct Stopped {
    at: f64,
    why: Stop,
}

/// A stopped path's refusal. A foot off the carrier past the band, on a
/// side the wall closes across, is the carrier crossing that side
/// ([`ImageRefusal::ClosedSide`]); anywhere else it is the carrier
/// leaving the wall ([`ImageRefusal::OffWall`]).
fn stopped<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    band: Band,
    stop: &Stopped,
    node: u32,
) -> ImageRefusal
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let (t0, t1) = read.domain;
    let t = t0 + (t1 - t0) * stop.at;
    match &stop.why {
        Stop::Unsettled(last_distance) => ImageRefusal::Foot {
            t,
            node,
            last_distance: *last_distance,
        },
        Stop::Off(_, uv, _) if on_closed_side(wall, *uv, band) => ImageRefusal::ClosedSide { t },
        Stop::Off(read, _, distance) => ImageRefusal::OffWall {
            t,
            read: read.clone(),
            distance: *distance,
            all: vec![t],
        },
    }
}

/// **The next foot of the path**, at the unit fraction `at` on either
/// side of the last: the projection's from the last foot's chart point,
/// so it is the last one's own sheet's and side's, not the wall's
/// nearest point found afresh, and it is a foot only where the carrier
/// stands within the band of it, decided as limb 1 decides a foot
/// ([`crate::ssi::certify::off_wall`]). Where the projection does not
/// settle (a carrier point near a focal line of the wall) or the foot is
/// off the carrier past the band (a step long enough to land on another
/// sheet), the path is followed through the halfway parameter instead,
/// `halvings` deep.
///
/// # Errors
///
/// Where no halving reaches a foot within the band: the fraction
/// nearest the last foot it stopped short of, and why.
fn follow<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    last: Foot,
    at: f64,
    band: Band,
    halvings: u32,
) -> Result<Foot, Stopped>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let why = match settle(wall, read.point(at), (last.uv.x, last.uv.y)) {
        Ok(foot) => {
            let foot = settled(at, foot);
            match crate::ssi::certify::off_wall::<T>(foot.standoff, band) {
                None => return Ok(foot),
                Some(read) => Stop::Off(read, foot.uv, foot.standoff),
            }
        }
        Err(last_distance) => Stop::Unsettled(last_distance),
    };
    let half = 0.5 * (last.at + at);
    let between = (last.at < half && half < at) || (at < half && half < last.at);
    if halvings == 0 || !between {
        return Err(Stopped { at, why });
    }
    let through = follow(read, wall, last, half, band, halvings - 1)?;
    follow(read, wall, through, at, band, halvings - 1)
}
