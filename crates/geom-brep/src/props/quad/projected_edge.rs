//! **A projected cylinder, sphere or torus image as the rotational lane
//! reads it** ([`ProjectedEdgeQ::of_image`]): the image's carrier and deck map
//! crossed into certification arithmetic, by the caller's lift, at any
//! scalar the image holds. An elliptic cylinder's image is its round one's,
//! and a plane section of it, whose stored image is a closed form, is read as
//! the conic it is there ([`ProjectedEdgeQ::of_section`]).

use geom_core::Bounds;
use geom_core::interval::{Interval, certified_hi};

use super::rotational::{FramedQ, ProjectedEdgeQ, RotationalChartQ};
use crate::pcurve_cache::projected::{form_frame, framed_conic};
use crate::pcurve_cache::{FramedCarrier, ProjectedChart, ProjectedImage};
use crate::props::PropsError;
use crate::props::bracket::{AbsEnclosure, exact_point as exact, mid, pt, tau_bracket};
use crate::props::rational_rim::rational_edge_q_split;

impl ProjectedEdgeQ {
    /// **A projected image on `chart` as the lane reads it**: `image`'s
    /// carrier in the chart's frame over the edge's carrier interval
    /// `(t0, t1)`, cut at its sector breaks, and its deck map's level
    /// part, each scalar crossed into certification arithmetic by `iv`;
    /// `ends`, the image's chart points at `t0` and `t1` as the loop reads
    /// it (its lift), are the caller's, read by the image's own evaluator
    /// at its scalar.
    ///
    /// # Errors
    ///
    /// [`PropsError::QuadratureUnsupported`] for an image whose inverse is
    /// not `chart`'s, a deck sign other than exactly `±1`, on the sphere a
    /// deck level that is not a name of the latitude, on the torus one
    /// that is not a name of the tube angle or a torus other than the
    /// chart's, inexact
    /// carrier interval ends, or a net the curved rims' rule cannot
    /// decompose ([`crate::props::rational_rim::rational_edge_q_split`]).
    pub fn of_image<T: geom_core::CertifiedBounds>(
        image: &ProjectedImage<T>,
        chart: RotationalChartQ,
        (t0, t1): (Interval, Interval),
        forward: bool,
        ends: [(Interval, Interval); 2],
        env: Interval,
        iv: impl Fn(T) -> Interval,
    ) -> Result<Self, PropsError> {
        let unsupported = |what| PropsError::QuadratureUnsupported { what };
        let sphere = match (image.chart(), chart) {
            (
                ProjectedChart::Cylinder,
                RotationalChartQ::Cylinder { .. } | RotationalChartQ::EllipticCylinder { .. },
            ) => false,
            (ProjectedChart::Sphere, RotationalChartQ::Sphere { .. }) => true,
            (ProjectedChart::Torus { major }, RotationalChartQ::Torus { major: own, .. }) => {
                // The tube angle's terms read the frame point about the
                // chart's own core, so the image's inverse must name it.
                let major = iv(*major);
                if major.ends().is_none() || major.ends() != own.ends() {
                    return Err(unsupported(
                        "a projected torus image whose major radius is not exactly its chart's",
                    ));
                }
                false
            }
            _ => {
                return Err(unsupported(
                    "a projected image on the rotational lane whose inverse is another chart's",
                ));
            }
        };
        let (_, v_off, v_sign) = image.deck();
        let v_sign = match exact(iv(v_sign)) {
            Some(s) if s == 1.0 || s == -1.0 => s,
            _ => {
                return Err(unsupported(
                    "a projected image whose deck map's level sign is not exactly ±1",
                ));
            }
        };
        // The sphere's terms read the latitude off the frame point, which
        // every name of the point shares: `v ↦ v + 2πk` and the twin's
        // `v ↦ π − v + 2πk`, so the deck's level is one of those.
        if sphere && !latitude_name(iv(v_off), v_sign) {
            return Err(unsupported(
                "a projected sphere image whose deck map's level is not a name of the latitude",
            ));
        }
        // The torus's terms read the tube angle's cosine and sine off the
        // frame point, and its rate, which are a name's only for whole
        // turns of the level: the torus has no twin.
        if matches!(chart, RotationalChartQ::Torus { .. })
            && !(v_sign > 0.0 && turns_name(iv(v_off), 0.0))
        {
            return Err(unsupported(
                "a projected torus image whose deck map's level is not a name of the tube angle",
            ));
        }
        let (Some(lo), Some(hi)) = (exact(t0), exact(t1)) else {
            return Err(unsupported(
                "a projected edge whose carrier interval ends are not exact parameters",
            ));
        };
        let breaks = image.breaks().interior();
        // A circle's or a line's breaks are on `s = (t − origin)/span`,
        // read where the image placed them: any `f64` cut tiles the
        // interval exactly. They guard no soundness (the rotational
        // lane's module docs, the edge terms): the rule's integrand reads
        // no branch.
        let cuts = |origin: T, span: T| {
            let (origin, span) = (iv(origin), iv(span));
            let mut cuts = vec![lo];
            cuts.extend(
                breaks
                    .iter()
                    .map(|&s| mid(origin + span * pt(s)))
                    .filter(|&t| lo < t && t < hi),
            );
            cuts.push(hi);
            cuts
        };
        let carrier = match image.carrier() {
            FramedCarrier::Net(net) => {
                let edge = rational_edge_q_split(
                    &geom_core::scalar_map::Reads::read_brackets(&**net),
                    (t0, t1),
                    true,
                    geom_core::Point3::origin(),
                    breaks,
                )?;
                let edge = edge.with_radials(image.reduced_radials(&iv));
                // Where the halves go is a schedule, which no bound rests on;
                // a cone's edges keep their own spans.
                FramedQ::Net(if sphere {
                    edge.graded_off_the_axis()
                } else {
                    edge
                })
            }
            &FramedCarrier::Conic {
                centre,
                a,
                b,
                origin,
                span,
            } => FramedQ::Conic {
                centre: crossed(centre, &iv),
                a: crossed(a, &iv),
                b: crossed(b, &iv),
                cuts: cuts(origin, span),
            },
            &FramedCarrier::Line {
                point,
                dir,
                origin,
                span,
            } => FramedQ::Line {
                point: crossed(point, &iv),
                dir: crossed(dir, &iv),
                cuts: cuts(origin, span),
            },
        };
        Ok(Self {
            carrier,
            v_off: iv(v_off),
            v_sign,
            forward,
            ends,
            env,
        })
    }

    /// **A plane section of the elliptic cylinder `wall`, as the conic it is
    /// on the round image** ([`crate::RoundWall::of`]): `section`, a circle or
    /// an ellipse, over `(t0, t1)`, whose stored image, a closed form, runs
    /// from `ends[0]` to `ends[1]` within `env` of it. `None` off an elliptic
    /// cylinder or a conic, or at inexact ends.
    ///
    /// The lane reads the section's projection from the axis and not the
    /// stored image, and on a wall a point's foot from the axis may be farther
    /// than its nearest, `(a/b + b/a)/2` times at the most. `env` is taken
    /// larger by the greater semi-axis over the lesser, which is over that.
    pub fn of_section<T: geom_core::CertifiedBounds>(
        (wall, section): (&geom::Surface<T>, &geom::Curve3<T>),
        (t0, t1): (T, T),
        forward: bool,
        ends: [(Interval, Interval); 2],
        env: Interval,
        iv: impl Fn(T) -> Interval,
    ) -> Option<Self> {
        let geom::Surface::EllipticCylinder { section: semi, .. } = wall else {
            return None;
        };
        let (origin, axes) = form_frame(wall)?;
        let FramedCarrier::Conic { centre, a, b, .. } =
            framed_conic(section, (t0, t1), (origin, &axes))?
        else {
            return None;
        };
        // On the image the section turns about the axis at the rate of its own
        // parameter, and a piece read whole stays off the axis under a half
        // turn: each is a quarter at most.
        let (lo, hi) = (exact(iv(t0))?, exact(iv(t1))?);
        let pieces = ((hi - lo) / core::f64::consts::FRAC_PI_2).ceil().max(1.0);
        let mut cuts: Vec<f64> = (0..)
            .map(|i: u32| f64::from(i))
            .take_while(|&i| i < pieces)
            .map(|i| lo + (hi - lo) * (i / pieces))
            .collect();
        cuts.push(hi);
        Some(Self {
            carrier: FramedQ::Conic {
                centre: crossed(centre, &iv),
                a: crossed(a, &iv),
                b: crossed(b, &iv),
                cuts,
            },
            v_off: pt(0.0),
            v_sign: 1.0,
            forward,
            ends,
            env: env * (iv(semi.greatest()) / iv(semi.least())),
        })
    }
}

fn crossed<T: geom_core::CertifiedBounds>(
    v: geom_core::Vec3<T>,
    iv: impl Fn(T) -> Interval,
) -> [Interval; 3] {
    [iv(v.x), iv(v.y), iv(v.z)]
}

/// Whether the deck level `v_off + v_sign·v` names the latitude `v`'s
/// point: `v_off` a whole number of turns (`v_sign = 1`) or a half turn
/// past one (`v_sign = −1`, the twin), to within the rounding of the
/// deck's own composition. The deck is built of exact steps, the twin's
/// `π` shift and reflection and whole-turn branch shifts, each one
/// rounding in `T`: a few ulps of `π` per step, about `1e-16` of a turn,
/// and `k` turns compose `k` such shifts. `1e-12·(1 + |k|)` turns holds
/// thousands of steps per turn and is far below any level offset a
/// chart map other than those could carry (`1e-9` rad already
/// refuses, `the_spheres_arm_refuses_what_it_cannot_read`).
fn latitude_name(v_off: Interval, v_sign: f64) -> bool {
    turns_name(v_off, if v_sign > 0.0 { 0.0 } else { 0.5 })
}

/// Whether `v_off` is `base` turns past a whole number of turns, to
/// within the deck's own rounding ([`latitude_name`]).
fn turns_name(v_off: Interval, base: f64) -> bool {
    let tau = tau_bracket();
    let turns = (v_off - pt(base) * tau) / tau;
    let k = mid(turns).round();
    let off = (turns - pt(k)).abs_enclosure();
    certified_hi(off) <= 1e-12 * (1.0 + k.abs())
}
