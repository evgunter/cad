//! **What a move of a body's boundary points by less than ε can change
//! its volume by** (`docs/DESIGN.md` `[tolerance.measure]`): a bound δ,
//! read off the body.
//!
//! # The bound
//!
//! Slide every point of the boundary straight to where the move puts it.
//! No point farther than ε from the boundary is crossed, so such a point
//! is in the moved body exactly where it was in this one, and the volume
//! changes by no more than what lies within ε of the boundary on one
//! side of it. That one-sided neighbourhood is measured by nearest
//! points. A point `q` within ε of the boundary has a nearest boundary
//! point `p`, which is
//!
//! - **inside a face**, and then `q` stands on the face's normal at `p`,
//!   at a height `t < ε`. The points that do fill at most
//!   `∫ dA ∫₀^ε |1 + t·κ₁|·|1 + t·κ₂| dt`, whichever side they are on, so
//!   `ε·A + ε²/2·∫(|κ₁| + |κ₂|) + ε³/3·∫|κ₁·κ₂|`; or
//! - **on an edge**, and then `q` lies in the tube of radius ε about the
//!   edge, of volume at most `π·ε²·L + 4π/3·ε³`. A vertex is a nearest
//!   point too, and needs no term of its own: in a body at rest every
//!   vertex ends an edge (an edgeless vertex is refused by tier 2, and a
//!   cone's apex or a pole that is a vertex has a seam or a rim ending at
//!   it), so its ball is in that edge's tube.
//!
//! No multiple of `ε·A` is such a bound: a needle that a body at rest may
//! hold changes by 2.645·ε·A, nearly all of it round its edges.
//!
//! **The move leaves a body.** Where two sides of the boundary stand under
//! 2ε apart, a move may pass them through each other. What is left then
//! bounds no solid and has no volume to compare, and the clause speaks of
//! the moves that leave one.
//!
//! **The boundary is read as it is stored, closed.** A face is taken to
//! end on its edges' curves, as those are stored. The border that a
//! trimmed face has on its own surface is within ε of the curve and need
//! not be the same one, so where the two part, an edge's length here is
//! its stored curve's.
//!
//! # Each kind of face
//!
//! [`face_excess`] is what a face adds past `ε·A`, `A` its own area and
//! `r` the radius of its kind:
//!
//! | kind | `∫(|κ₁|+|κ₂|)` | `∫|κ₁·κ₂|` |
//! |---|---|---|
//! | plane | 0 | 0 |
//! | cylinder | `A/r` | 0 |
//! | elliptic cylinder | `A·a/b²`, `a` the longer semi-axis | 0 |
//! | sphere | `2A/r` | `A/r²` |
//! | torus, spindle | `A/r + 8π·r` | `8π` |
//! | cone | `2π·cos α·S`, `S` the farthest the face reaches from the apex | 0 |
//!
//! An elliptic cylinder is charged at its section's greatest curvature,
//! which is at the ends of the longer axis.
//!
//! A spheroid's two integrals are not written yet, and its face refuses.
//!
//! A torus's second curvature is `cos v/(R + r·cos v)`, which its area
//! element cancels: the integrals are the whole chart's, `2π·r·∫|cos v|`
//! and `2π·∫|cos v|`. A cone's is `1/(s·tan α)` at the slant distance `s`,
//! under `s·sin α ds dφ`, so it is finite at the apex.
//!
//! **A spline face's curvature is not read** (its integral runs to
//! infinity toward a degenerate corner). It is cut into parts
//! ([`Parts`]). Let a part's unit normals all stand within an angle θ of
//! one axis, and let `p`, inside the face, be the nearest point of a `q`
//! at a height `t < ε` on the part's normal there. Take the axis as
//! upright. Then `q` stands at most `ε·sin θ` to the side of `p`. Follow
//! the part from `p` toward `q` as seen along the axis, where it climbs at
//! most `tan θ` per metre. Either it reaches the point under `q`, and `q`
//! is between 0 and `ε/cos θ` above it; or it runs out at a border point
//! `b`, and `q` is within `ε·sin θ` to the side of `b` and in a range of
//! heights `H = ε·(1 + 2·sin θ·tan θ)` over it. The first fill at most
//! `ε·a/cos θ` over a part of area `a`. The second lie in an upright
//! cylinder of radius `ε·sin θ` and height `H` carried along the border
//! ([`leaning`]), which is nothing beside `ε·a` for a flat part.
//!
//! That asks for one normal at `p`, so a face with a crease inside it is
//! not covered: a body at rest holds none (`topo`'s `CreasedSurface`).
//!
//! A part with no such axis (one that touches a pole) is held in a ball,
//! and its `q` in that ball grown by ε. Such a part is halved until the
//! ball is nothing beside `ε·A`, or is all ε.

use geom::{NurbsSurface, Surface};
use geom_core::Real;
use geom_core::interval::{Interval, certified_hi, certified_lo};

use crate::patch_bound::{Ball, PartAt, PartRead, Parts, PatchBoundError};
use crate::props::{LoopEdge, PropsError};

/// The steepest a part's normals may stand off its axis, as the sine: a
/// flatter part charges `ε·a` at most `1/√(1 − s²)` times over, 16%. A
/// means: it sets how loose a spline face's bound is and how many parts
/// it takes. An imported dome comes out 9% over at 0.5, and at 0.25 it is
/// 4% over and takes three times the parts.
const STEEPEST: f64 = 0.5;

/// The share of `ε·A` that the balls round a face's poles may come to
/// before they are halved no further. A means, as [`STEEPEST`].
const POLE_SHARE: f64 = 1.0 / 1024.0;

/// How many parts one spline face is read on, past its span cells: the
/// parts that are left are charged as they stand, each what bounds it.
/// A chart whose neighbouring weights are ten times apart or more can run
/// out of them, and its bound is then many times too large
/// (`work/scalar/a-spline-with-weights-ten-times-apart-has-a-useless-volume-change.md`).
// work-bound: cap — the parts left are charged whole, a looser bound than more would leave, and the measure can end undetermined on it
const MOST_PARTS: usize = 2048;

/// `x` as an interval.
fn at(x: f64) -> Interval {
    // from_f64: concrete — an f64 bound or constant, as its point
    Interval::from_f64(x)
}

/// `π·ρ²·length + 4π/3·ρ³`: every point within `ρ` of a curve of
/// `length` lies in this volume.
fn tube(length: Interval, rho: Interval) -> Interval {
    let pi = Interval::pi();
    pi * rho.powi(2) * length + ball(rho)
}

/// The greatest slant height of a cone face, from above: how far a point
/// of it stands from its apex `site`, which is greatest on its boundary,
/// read off its edges' covers. An edge with no cover answers an
/// uncertified number, which [`bounded`] refuses.
fn slant(site: geom_core::Point3<Interval>, loops: &[Vec<LoopEdge<Interval>>]) -> Interval {
    let site = geom::cover::Site::Point(site);
    loops.iter().flatten().fold(Interval::zero(), |far, e| {
        let cover = e
            .carrier
            .cover_over(geom::cover::ParamWindow::new(e.t0, e.t1));
        cover.map_or(at(f64::NAN), |cover| far.max(cover.farthest_from(&site)))
    })
}

/// The volume of a ball of radius `rho`.
fn ball(rho: Interval) -> Interval {
    Interval::pi() * rho * rho.powi(2) * at(4.0) / at(3.0)
}

/// **The points that lean past a border of `length`** (module docs), off
/// a part whose normals stand within an angle of sine `sine` of its axis:
/// an upright cylinder of radius `a = ε·sin θ` and height `H` carried
/// along the border fills at most its own volume and the border's length
/// times the most it covers seen from any side, `2·a·H + π·a²`.
fn leaning(length: Interval, sine: Interval, eps: Interval) -> Interval {
    let (one, two) = (Interval::one(), at(2.0));
    let tangent = sine / (one - sine.powi(2)).sqrt();
    let (a, height) = (eps * sine, eps * (one + two * sine * tangent));
    let base = Interval::pi() * a.powi(2);
    base * height + length * (two * a * height + base)
}

/// An edge's length, from above.
fn length(e: &LoopEdge<Interval>) -> Interval {
    geom::carrier_speed::length_hi::<Interval>(&e.carrier, e.t0, e.t1)
}

/// A bound that came out a number, or the refusal of one that did not.
fn bounded(x: Interval) -> Result<f64, PropsError> {
    let hi = certified_hi(x);
    if x.is_certified() && hi.is_finite() {
        Ok(hi.max(0.0))
    } else {
        Err(PropsError::QuadratureUnsupported {
            what: "a face or an edge with no finite bound on what a move of its points changes",
        })
    }
}

/// **The volume within `eps` of an edge**, an upper bound (m³): what the
/// edge adds to the change (module docs). The sum it is a term of is a
/// bound for a body at rest: every vertex ends an edge, and none is left
/// out of it.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] where the edge has no finite
/// length bound.
pub fn edge_change(e: &LoopEdge<Interval>, eps: f64) -> Result<f64, PropsError> {
    bounded(tube(length(e), at(eps)))
}

/// **What a face adds to the change past `eps` times its area**, an
/// upper bound (m³): the module docs' table for an analytic kind, the
/// parts for a spline. `loops` are the face's, and `area` its certified
/// area, read at its upper end. The face is one of a body at rest: it has
/// one normal at every point inside it, so no crease, and its boundary is
/// its edges', each charged by [`edge_change`].
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] where the face's kind is bounded
/// by no finite number: a spheroid, a spline past the degree its parts
/// are read at, or an area that is not certified.
pub fn face_excess(
    surface: &Surface<Interval>,
    loops: &[Vec<LoopEdge<Interval>>],
    area: Interval,
    eps: f64,
) -> Result<f64, PropsError> {
    let (area, eps) = (at(bounded(area)?), at(eps));
    // `ε²/2·bend + ε³/3·gauss`, the two integrals of the table.
    let excess = |bend: Interval, gauss: Interval| {
        eps.powi(2) * bend / at(2.0) + eps * eps.powi(2) * gauss / at(3.0)
    };
    let zero = Interval::zero();
    let eight_pi = Interval::pi() * at(8.0);
    let ringed = |tube: Interval| excess(area / tube + eight_pi * tube, eight_pi);
    let change = match surface {
        Surface::Plane { .. } => zero,
        Surface::Cylinder { radius, .. } => excess(area / radius.get(), zero),
        Surface::EllipticCylinder { section, .. } => {
            excess(area * section.greatest() / section.least().powi(2), zero)
        }
        Surface::Sphere { radius, .. } => {
            let r = radius.get();
            excess(at(2.0) * area / r, area / r.powi(2))
        }
        // A spheroid's two integrals are not written yet.
        Surface::Spheroid { .. } => {
            return Err(PropsError::QuadratureUnsupported {
                what: "a spheroid's face, whose curvature is not integrated yet",
            });
        }
        Surface::Torus { ring, .. } => ringed(ring.minor_radius()),
        Surface::Spindle { sheet, .. } => ringed(sheet.minor_radius()),
        Surface::Cone(cone) => {
            let slant = slant(cone.apex(), loops);
            excess(Interval::tau() * cone.slope().cos() * slant, zero)
        }
        Surface::Nurbs(_) | Surface::Approx(_) => {
            let Some(chart) = surface.spline_chart() else {
                unreachable!("a spline surface has a spline chart")
            };
            let parts = parts_excess(chart, area, eps).map_err(|refusal| {
                PropsError::QuadratureUnsupported {
                    what: refusal.note(),
                }
            })?;
            // The face's own trims border its parts too.
            let trims = loops
                .iter()
                .flatten()
                .fold(zero, |sum, e| sum + leaning(length(e), parts.steepest, eps));
            eps * parts.tilt + parts.rest + trims
        }
    };
    bounded(change)
}

/// What a spline chart's parts add.
struct PartsExcess {
    /// The area that their normals' tilt is worth (m²), charged ε thick:
    /// `Σ(1/cos θ − 1)·a`.
    tilt: Interval,
    /// What leans past their borders, and the balls (m³).
    rest: Interval,
    /// The greatest `sin θ` a part was charged at.
    steepest: Interval,
    /// How many parts were read, those cut again among them.
    #[cfg(test)]
    read: usize,
}

/// How one part is charged.
enum Charge {
    /// Its normals stand within θ of an axis: `sin θ`.
    Sheet(Interval),
    /// Held in a ball grown by ε: the ball's volume.
    Ball(Interval),
}

/// **A spline chart's parts** (module docs), over a face of area at most
/// `area`: each cut in two until its normals stand close enough to one
/// axis ([`STEEPEST`]), or the ball that holds it is small beside `ε·A`
/// ([`POLE_SHARE`]) or is no wider than ε, which halving would not shrink.
fn parts_excess(
    chart: &NurbsSurface<Interval>,
    area: Interval,
    eps: Interval,
) -> Result<PartsExcess, PatchBoundError> {
    let parts = Parts::of(chart)?;
    let mut open: std::collections::VecDeque<PartAt> = parts.whole().collect();
    let most = open.len() + MOST_PARTS;
    let small = certified_lo((eps * area * at(POLE_SHARE)).max(ball(eps * at(2.0))));
    let (mut read, one, zero) = (0usize, Interval::one(), Interval::zero());
    let (mut tilt, mut rest, mut steepest) = (zero, zero, zero);
    // First in, first read, so that a budget that runs out has read the
    // chart evenly.
    let search = geom_core::work::Search::open();
    while let Some(part) = open.pop_front() {
        search.round();
        read += 1;
        let cell = parts.read(part);
        let normal = cell.s_u.cross(&cell.s_v);
        let sheet = sine(&normal).map(at);
        let held = held_ball(part, &cell, eps);
        let flat = sheet.filter(|s| certified_hi(*s) <= STEEPEST);
        let charge = match (flat, sheet) {
            (Some(sine), _) => Charge::Sheet(sine),
            (None, _) if certified_hi(held) <= small => Charge::Ball(held),
            (None, _) if read + open.len() < most => {
                if let Some(halves) = halved(part, &cell) {
                    open.extend(halves);
                    continue;
                }
                sheet.map_or(Charge::Ball(held), Charge::Sheet)
            }
            (None, Some(sine)) => Charge::Sheet(sine),
            (None, None) => Charge::Ball(held),
        };
        match charge {
            Charge::Sheet(sine) => {
                let (du, dv) = spans_of(part);
                let (su, sv) = (at(cell.s_u_sup) * du, at(cell.s_v_sup) * dv);
                tilt = tilt + (over_cosine(sine) - one) * normal.norm_sq().sqrt() * du * dv;
                rest = rest + (leaning(su, sine, eps) + leaning(sv, sine, eps)) * at(2.0);
                steepest = steepest.max(sine);
            }
            Charge::Ball(volume) => rest = rest + volume,
        }
    }
    // The tilt of the parts the face covers is no more than the whole
    // chart's, nor than the steepest part's over the face's own area.
    let tilt = tilt.min((over_cosine(steepest) - one) * area);
    Ok(PartsExcess {
        tilt,
        rest,
        steepest,
        #[cfg(test)]
        read,
    })
}

/// A part's parameter extents.
fn spans_of(part: PartAt) -> (Interval, Interval) {
    (at(part.u.1) - at(part.u.0), at(part.v.1) - at(part.v.0))
}

/// The sine of the widest angle a part's normals stand at off its axis,
/// from above, `normal` the ball of its `S_u × S_v`; `None` where no axis
/// is certified.
fn sine(normal: &Ball) -> Option<f64> {
    if !normal.is_certified() {
        return None;
    }
    // Every normal lies within `reach` of the centre, so at an angle of
    // sine at most `reach/‖centre‖` off it.
    let centre = normal
        .centre
        .iter()
        .fold(Interval::zero(), |sum, c| sum + c.powi(2))
        .sqrt();
    let sine = certified_hi(at(normal.reach) / centre);
    (sine < 1.0).then_some(sine)
}

/// `1/cos θ`, off `sin θ`.
fn over_cosine(sine: Interval) -> Interval {
    Interval::one() / (Interval::one() - sine.powi(2)).sqrt()
}

/// The volume of a ball that holds a part, grown by `eps`: every point of
/// the part is within half its two extents' lengths of its middle.
fn held_ball(part: PartAt, cell: &PartRead, eps: Interval) -> Interval {
    let (du, dv) = spans_of(part);
    let reach = (at(cell.s_u_sup) * du + at(cell.s_v_sup) * dv) / at(2.0);
    ball(reach + eps)
}

/// A part's two halves, cut across the longer of its two extents; `None`
/// where it cannot be cut. Which way a part is cut decides no bound, only
/// how many parts it takes: the first derivatives say it, and a pole,
/// where a side has no length, is come at squarely.
fn halved(part: PartAt, cell: &PartRead) -> Option<[PartAt; 2]> {
    let (du, dv) = (part.u.1 - part.u.0, part.v.1 - part.v.0);
    let cut = |(lo, hi): (f64, f64)| {
        let mid = geom_core::mid_param(lo, hi);
        (lo < mid && mid < hi).then_some([(lo, mid), (mid, hi)])
    };
    let along_u = || Some(cut(part.u)?.map(|u| PartAt { u, ..part }));
    let along_v = || Some(cut(part.v)?.map(|v| PartAt { v, ..part }));
    if cell.s_u_sup * du > cell.s_v_sup * dv {
        along_u().or_else(along_v)
    } else {
        along_v().or_else(along_u)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::scalar_map::Included;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{KnotVector, Point3};

    /// The octant of a sphere of radius `r` about the origin, its pole
    /// row one point.
    fn octant(r: f64) -> NurbsSurface<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("knots");
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let arc = [(1.0, 0.0, 1.0), (1.0, 1.0, s), (0.0, 1.0, 1.0)];
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (x, y, w) in arc {
            for (rho, z, m) in arc {
                control.push(Point3::new(r * rho * x, r * rho * y, r * z));
                weights.push(w * m);
            }
        }
        NurbsSurface::new(kv.clone(), kv, control, weights).expect("an octant")
    }

    /// A quarter of a cylinder wall of radius `r` and height `h`.
    fn quarter(r: f64, h: f64) -> NurbsSurface<f64> {
        let kv = |knots: Vec<f64>, degree| KnotVector::clamped(knots, degree).expect("knots");
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, s), (0.0, 1.0, 1.0)] {
            for z in [0.0, h] {
                control.push(Point3::new(r * x, r * y, z));
                weights.push(w);
            }
        }
        let (u, v) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
        NurbsSurface::new(kv(u, 2), kv(v, 1), control, weights).expect("a wall")
    }

    /// A waved rational patch over `[0, r]²`, its knots interior.
    fn waved(r: f64) -> NurbsSurface<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0], 2).expect("knots");
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for i in 0..4u32 {
            for j in 0..4u32 {
                let (x, y) = (f64::from(i) / 3.0, f64::from(j) / 3.0);
                let z = 0.4 * x * (1.0 - y) - 0.3 * y * y;
                control.push(Point3::new(r * x, r * y, r * z));
                weights.push(1.0 + 0.2 * f64::from((i * 4 + j) % 3));
            }
        }
        NurbsSurface::new(kv.clone(), kv, control, weights).expect("a patch")
    }

    /// The waved patch with its weights from 1 to 100, neighbours far
    /// apart.
    fn weighted(r: f64) -> NurbsSurface<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0], 2).expect("knots");
        let weights = (0..16).map(|i| [1.0, 100.0, 10.0][i % 3]).collect();
        NurbsSurface::new(kv.clone(), kv, waved(r).control().to_vec(), weights).expect("a patch")
    }

    /// A roof over `[0, r]²`, creased along `u = 0.5`, a knot as often as
    /// the degree, and curved on either side of it.
    fn creased(r: f64) -> NurbsSurface<f64> {
        let kv = |knots: Vec<f64>, degree| KnotVector::clamped(knots, degree).expect("knots");
        let mut control = Vec::new();
        for (x, z) in [(0.0, 0.0), (0.25, 0.4), (0.5, 0.5), (0.75, 0.0), (1.0, 0.1)] {
            for y in [0.0, 1.0] {
                control.push(Point3::new(r * x, r * y, r * z * (1.0 + 0.5 * y)));
            }
        }
        let u = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
        let weights = vec![1.0; control.len()];
        NurbsSurface::new(kv(u, 2), kv(vec![0.0, 0.0, 1.0, 1.0], 1), control, weights)
            .expect("a roof")
    }

    /// **A curved face's own terms hold the shell over it**, with no edge
    /// to help them: per analytic kind, the points within ε of the face on
    /// its bulging side, less `ε·A`, at a size of a few ε. Exact but for
    /// the two rings, whose bound is the whole tube's, and the elliptic
    /// cylinder, whose bound is its greatest curvature's.
    ///
    /// Red where any one kind's terms are dropped.
    #[test]
    fn each_kinds_own_terms_hold_the_shell_over_it() {
        use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI, TAU};
        let tol = geom_core::Tol::witness();
        let axes = [
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
        ];
        let frame = || geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axes[0], axes[1]);
        let radius = |r| geom::Radius::fixture(r, tol);
        // The outward half of a ring's tube, `|θ| ≤ π/2`: its area, and
        // the shell over it less `A`.
        let half_ring = |big: f64, r: f64| {
            let cubed = ((r + 1.0).powi(3) - r.powi(3)) / 3.0;
            let area = TAU * r * (PI * big + 2.0 * r);
            (area, TAU * (PI * big * (r + 0.5) + 2.0 * cubed) - area)
        };
        let (torus_area, torus_shell) = half_ring(5.0, 3.0);
        let (spindle_area, spindle_shell) = half_ring(3.0, 5.0);
        // A cone of slant 7 about its apex, bounded by its one rim.
        let rim = geom::Curve3::Circle(geom::Circle::new(
            frame().with_origin(Point3::new(0.0, 0.0, 7.0 * FRAC_1_SQRT_2)),
            geom_core::Size::fixture(7.0 * FRAC_1_SQRT_2),
        ));
        let rim = rim.included::<Interval>();
        let rim = LoopEdge::hand_built(rim, Interval::zero(), Interval::tau(), true, 0, 0);
        let rows = [
            (
                Surface::Cylinder {
                    frame: frame(),
                    radius: radius(3.0),
                },
                vec![],
                (TAU * 3.0 * 7.0, TAU * 7.0 / 2.0),
                1.0,
            ),
            // The shell over a convex section of any shape is the ring its
            // whole turn sweeps: `ε·P + π·ε²`.
            (
                Surface::EllipticCylinder {
                    frame: frame(),
                    section: geom::SectionAxes::fixture(4.0, 3.0, tol),
                },
                vec![],
                (22.103_492_160_709_504 * 7.0, TAU * 7.0 / 2.0),
                1.6,
            ),
            (
                Surface::Sphere {
                    frame: frame(),
                    radius: radius(3.0),
                },
                vec![],
                (2.0 * TAU * 9.0, 2.0 * TAU * (3.0 + 1.0 / 3.0)),
                1.0,
            ),
            (
                Surface::Cone(geom::Cone::at_apex(
                    frame(),
                    geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
                )),
                vec![vec![rim]],
                (PI * 49.0 * FRAC_1_SQRT_2, PI * FRAC_1_SQRT_2 * 7.0),
                1.0,
            ),
            (
                Surface::Torus {
                    frame: frame(),
                    ring: geom::RingTorus::fixture(5.0, 3.0, tol),
                },
                vec![],
                (torus_area, torus_shell),
                1.5,
            ),
            (
                Surface::Spindle {
                    frame: frame(),
                    sheet: geom::SpindleSheet::fixture(3.0, 5.0, tol),
                },
                vec![],
                (spindle_area, spindle_shell),
                1.5,
            ),
        ];
        for (surface, loops, (area, shell), loose) in rows {
            let lifted = surface.included::<Interval>();
            let excess =
                face_excess(&lifted, &loops, Interval::from_f64(area), 1.0).expect("bounded");
            let what = surface.kind();
            println!("{what:?}: shell {shell}, excess {excess}");
            assert!(
                excess >= shell * (1.0 - 1e-12),
                "{what:?}: {excess} is short of {shell}"
            );
            assert!(
                excess <= loose * shell * (1.0 + 1e-9),
                "{what:?}: {excess} is far past {shell}"
            );
        }
    }

    /// **What leans past a spline part's border is charged**: over a
    /// quarter of a cylinder wall 4ε in radius, whose shell is an eighth
    /// more than `ε·A`, past the 4% that its parts' tilt is allowed.
    ///
    /// Red where the parts' borders are not charged.
    #[test]
    fn a_tight_wall_of_parts_holds_the_shell_over_it() {
        let (r, h) = (4.0, 40.0);
        let chart = Surface::Nurbs(std::sync::Arc::new(quarter(r, h).included::<Interval>()));
        let quarter_turn = core::f64::consts::FRAC_PI_2;
        let (area, shell) = (quarter_turn * r * h, quarter_turn * h / 2.0);
        let excess = face_excess(&chart, &[], Interval::from_f64(area), 1.0).expect("bounded");
        println!("shell {shell}, excess {excess}");
        assert!(excess >= shell, "{excess} is short of {shell}");
        assert!(
            area + excess <= 3.0 * (area + shell),
            "{excess} is far past {shell}"
        );
    }

    /// A wall 1 high over an arc of radius `r` and half angle `half`,
    /// facing out along x at its middle, and its two arcs' edges.
    fn arc_wall(r: f64, half: f64) -> (Surface<Interval>, Vec<LoopEdge<Interval>>) {
        let kv = |knots: Vec<f64>, degree| KnotVector::clamped(knots, degree).expect("knots");
        let (sin, cos) = half.sin_cos();
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (x, y, w) in [(cos, -sin, 1.0), (1.0 / cos, 0.0, cos), (cos, sin, 1.0)] {
            for z in [0.0, 1.0] {
                control.push(Point3::new(r * x, r * y, z));
                weights.push(w);
            }
        }
        let (u, v) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
        let net = NurbsSurface::new(kv(u, 2), kv(v, 1), control, weights).expect("a wall");
        let edges = [0.0, 1.0].map(|z| {
            let frame = geom::Frame::new(
                Point3::new(0.0, 0.0, z),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            );
            let arc = geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)));
            let (t0, t1) = (at(-half), at(half));
            LoopEdge::hand_built(arc.included::<Interval>(), t0, t1, true, 0, 0)
        });
        let chart = Surface::Nurbs(std::sync::Arc::new(net.included::<Interval>()));
        (chart, edges.into())
    }

    /// **A part is charged for its tilt**: over a wall whose normals turn
    /// 0.1 either way of its middle's, which is one part, `(1/cos θ − 1)·a`
    /// at the angle they do turn, read apart from what leans past its
    /// borders, which over a whole face covers it.
    ///
    /// Red where `1/cos θ` is read as 1.
    #[test]
    fn a_part_is_charged_for_its_tilt() {
        let (r, half) = (3.0, 0.1f64);
        let (chart, _) = arc_wall(r, half);
        let area = 2.0 * half * r;
        let chart = chart.spline_chart().expect("a spline");
        let parts = parts_excess(chart, at(area), at(1e-6)).expect("read");
        let (tilt, least) = (parts.tilt.hi(), (1.0 / half.cos() - 1.0) * area);
        println!("tilt {tilt}, least {least}, steepest {:?}", parts.steepest);
        assert!(tilt >= least, "{tilt} is short of {least}");
        assert!(tilt <= 6.0 * least, "{tilt} is far past {least}");
    }

    /// **A face's own trims border its parts too**: with its edges and
    /// without them, a spline face differs by what leans past those edges
    /// and by nothing else. Off a wall whose normals turn 0.1 either way,
    /// that is at least a slab ε high and `2ε·sin 0.1` wide along each.
    ///
    /// Red where the trims are not charged.
    #[test]
    fn a_spline_faces_trims_are_charged() {
        let (r, half, eps) = (3.0, 0.1f64, 1e-3);
        let (chart, edges) = arc_wall(r, half);
        let area = at(2.0 * half * r);
        let length = 2.0 * edges.len() as f64 * half * r;
        let read = |loops: &[Vec<_>]| face_excess(&chart, loops, area, eps).expect("bounded");
        let trims = read(&[edges]) - read(&[]);
        let least = length * 2.0 * eps * half.sin() * eps;
        println!("trims {trims:e}, least {least:e}");
        assert!(trims >= least, "{trims:e} is short of {least:e}");
        assert!(trims <= 4.0 * least, "{trims:e} is far past {least:e}");
    }

    /// **A spline that touches a pole is bounded, and no more loosely than
    /// its size leaves it**: over an octant of a ball, `ε·A` and the excess
    /// hold the shell ε thick over it, at a radius of 40ε, where what the
    /// parts add past `ε·A` is as much again, and at 4000ε, where it is the
    /// 14% that their own tilt and borders come to. At 0.2ε the whole octant
    /// is one ball, grown by ε, and `ε·A` is nothing beside it.
    #[test]
    fn a_patch_with_a_pole_holds_the_shell_over_it() {
        for (r, loose) in [(0.2f64, 20.0), (2.0, 40.0), (40.0, 2.2), (4000.0, 1.16)] {
            let chart = Surface::Nurbs(std::sync::Arc::new(octant(r).included::<Interval>()));
            let area = core::f64::consts::PI * r * r / 2.0;
            let excess = face_excess(&chart, &[], Interval::from_f64(area), 1.0).expect("bounded");
            // ((r + 1)³ − r³)/3, without the cancellation.
            let shell = core::f64::consts::PI / 2.0 * (r * r + r + 1.0 / 3.0);
            let bound = area + excess;
            println!("r {r}: shell {shell}, bound {bound}, ε·A {area}");
            assert!(bound >= shell, "{r}: {bound} is short of {shell}");
            assert!(bound <= loose * shell, "{r}: {bound} is far past {shell}");
        }
    }

    /// **A quarter of a dome takes some hundreds of parts**, at the run's
    /// own scale: 1 m across at 1e-9 m, one side of its chart the pole.
    /// Each part costs a reading of the chart, and a claim on a volume
    /// reads them all before it reads anything else, so the count is what
    /// keeps the bound cheap beside the rest of the claim.
    ///
    /// Red where parts are cut to a finer angle, or a pole is not come at
    /// squarely.
    #[test]
    fn a_domes_quarter_takes_few_parts() {
        let chart = octant(1.0).included::<Interval>();
        let area = at(core::f64::consts::FRAC_PI_2);
        let parts = parts_excess(&chart, area, at(1e-9)).expect("read");
        println!("read {}", parts.read);
        assert!(parts.read <= 500, "{}", parts.read);
    }

    /// **What a part is charged holds what it charges for**, over parts
    /// cut down to sixteenths, the ones at a pole, beside a crease and
    /// under weights far apart among them: at every
    /// point sampled in a part, the normal stands within the part's angle
    /// of its axis, the partials are under their sups, and the point lies
    /// in the ball that holds the part.
    #[test]
    fn a_parts_angle_and_ball_hold_what_is_in_it() {
        // The weighted net's parts have no axis yet at this size: its
        // partials and its balls are what is held.
        for (net, name, leans) in [
            (octant(1.0), "octant", true),
            (waved(1.0), "waved", true),
            (weighted(1.0), "weighted", false),
            (creased(1.0), "creased", true),
        ] {
            let mut angled = 0u32;
            let lifted = net.included::<Interval>();
            let parts = Parts::of(&lifted).expect("read");
            let mut open: Vec<PartAt> = parts.whole().collect();
            for _ in 0..4 {
                open = open
                    .into_iter()
                    .flat_map(|part| halved(part, &parts.read(part)).expect("a wide part is cut"))
                    .collect();
            }
            for part in open {
                let cell = parts.read(part);
                let (u, v) = (part.u, part.v);
                let jet = |a: f64, b: f64| {
                    let at = |(lo, hi): (f64, f64), t: f64| lo + (hi - lo) * t;
                    net.ders(at(u, a), at(v, b))
                };
                let middle = jet(0.5, 0.5).point;
                let reach = {
                    let (du, dv) = (u.1 - u.0, v.1 - v.0);
                    0.5 * (cell.s_u_sup * du + cell.s_v_sup * dv)
                };
                let far = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                    .map(|(a, b)| (jet(a, b).point - middle).norm())
                    .into_iter()
                    .fold(0.0, f64::max);
                assert!(
                    held_ball(part, &cell, at(0.0)).hi() * (1.0 + 1e-9) >= ball(at(far)).lo(),
                    "{part:?}: the ball it is charged at"
                );
                let turned = cell.s_u.cross(&cell.s_v);
                let area = turned.norm_sq().sqrt().hi();
                let axis = turned.centre.map(|c| c.lo());
                let axis = geom_core::Vec3::new(axis[0], axis[1], axis[2]);
                let widest = sine(&turned);
                angled += u32::from(widest.is_some_and(|s| s <= STEEPEST));
                for (a, b) in [
                    (0.1, 0.9),
                    (0.5, 0.5),
                    (0.95, 0.05),
                    (0.99, 0.99),
                    (0.0, 0.0),
                ] {
                    let jet = jet(a, b);
                    let near = 1.0 + 1e-9;
                    assert!(
                        (jet.point - middle).norm() <= reach * near,
                        "{part:?}: ball"
                    );
                    assert!(jet.du.norm() <= cell.s_u_sup * near, "{part:?}: S_u");
                    assert!(jet.dv.norm() <= cell.s_v_sup * near, "{part:?}: S_v");
                    let normal = jet.du.cross(jet.dv);
                    assert!(normal.norm() <= area * near, "{part:?}: area");
                    if let Some(sin) = widest {
                        let off = normal.cross(axis).norm();
                        assert!(
                            off <= (sin + 1e-9) * normal.norm() * axis.norm()
                                && normal.dot(axis) > 0.0,
                            "{part:?}: angle"
                        );
                    }
                }
            }
            assert_eq!(angled > 0, leans, "{name}: {angled} read by their angle");
        }
    }

    /// **A partial elliptic face's excess holds its bend at the sharp
    /// end**: the face's own `ε²/2·∬κ dA`, the turn of its normal times its
    /// height, over a patch about each end of each axis.
    ///
    /// Mutants: the longer semi-axis over the shorter alone, or either
    /// semi-axis's circle, each low at the sharp end.
    #[test]
    fn a_partial_elliptic_faces_excess_holds_its_sharp_end() {
        use core::f64::consts::FRAC_PI_2;
        let eps = 1e-6;
        for (a, b) in [(1.0, 0.1), (0.1, 1.0)] {
            let wall: Surface<Interval> = Surface::EllipticCylinder {
                frame: geom::Frame::new(
                    Point3::origin(),
                    geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
                section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
            }
            .included();
            for (mid, half) in [(0.0, 0.05), (FRAC_PI_2, 0.05), (0.7, 0.3)] {
                let ends: [f64; 2] = [mid - half, mid + half];
                // The normal runs along `(b cos u, a sin u)`.
                let turned = ends.map(|u| (a * u.sin()).atan2(b * u.cos()));
                let turn = (turned[1] - turned[0]).abs();
                let n = 2000;
                let step = 2.0 * half / f64::from(n);
                let area: f64 = (0..n)
                    .map(|i| ends[0] + step * (f64::from(i) + 0.5))
                    .map(|u| step * (a * u.sin()).hypot(b * u.cos()))
                    .sum();
                let excess = face_excess(&wall, &[], at(area), eps).expect("a bound");
                let want = 0.5 * eps * eps * turn;
                assert!(
                    excess >= want * (1.0 - 1e-6),
                    "({a}, {b}) about {mid}: {excess} under {want}"
                );
            }
        }
    }
}
