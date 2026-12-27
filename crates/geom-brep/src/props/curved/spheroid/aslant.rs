//! **A spheroid face of any plane sections, enclosed**: the form of
//! [`IsoFace::over_the_poles`](super::IsoFace) with every edge's integral
//! read by the certified rule ([`crate::props::quad`]'s `spheroid_rim`), and
//! the volume by the sphere's own closed form.
//!
//! **One rule for every edge.** A parallel, a meridian and an edge aslant
//! are read alike once a face is here: a meridian's integral encloses zero.
//! Which door a face goes through ([`reads_by_quadrature`]) is a choice of
//! method and never of its measure. What an edge off the spheroid adds is
//! held as the closed form's is ([`super::carried`]).

use geom::Surface;
use geom_core::interval::Interval;
use geom_core::{Band, Decide, Margin, Point3, Real};

use super::super::loops_vector_area;
use super::super::{Premise, RimRead, require_zero};
use super::carried::{Carried, Image, Round};
use super::{Stretch, unbuilt, whole_mean, with_vertices};
use crate::props::bracket::{hi_or_refuse, lo_or_refuse, mid, pt};
use crate::props::quad::spheroid_rim::{Wave, integral};
use crate::props::quad::{
    Accept, AreaRounds, FaceCutBounds, LaneRun, RoundWindow, Run, face_extent,
};
use crate::props::taylor::SETTLED;
use crate::props::trig::{rotate, spread_cos, spread_sin, trig_at};
use crate::props::{LoopEdge, PropsError, loops_anchor};

/// The most panels one edge is read by. A whole circle takes some 350 at
/// 100:1 at worst, and 460 at a million to one.
// work-bound: cap — an edge that these do not settle is refused, its area not read
const PANELS: usize = 1024;

/// Weight of one panel, in [`crate::props::quad::KERNEL_QUESTION_WORK`]'s
/// unit, where ten are 9.1 µs: it takes 140 to 330 µs in release, the more
/// beside a pole.
// work-bound: unspendable — no loop: what a panel is charged
const W_PANEL: usize = 236;

/// Weight of one pair of pieces that two edges are shown apart by, in the
/// same unit: two microseconds in release.
// work-bound: unspendable — no loop: what a pair is charged
const W_PAIR: usize = 2;

/// The arcs that an edge's distance from its spheroid is read over at most
/// ([`Stretch::distance`]).
// work-bound: construction — what is left wide is still a bound from above
const ARCS: usize = 512;

/// **Whether a spheroid face is read by the certified quadrature**
/// ([`spheroid_face_rounds`]): wherever the closed form does not carry an edge
/// back as a parallel or a meridian (`Stretch::edge`, the decision that it
/// reads the edge by). The quadrature is right for those too, so an edge in
/// the band is read there, and one that neither reads is refused there for
/// what it is. `false` on every other kind of surface.
pub fn reads_by_quadrature<'a, T: Decide + 'a>(
    surface: &Surface<T>,
    mut edges: impl Iterator<Item = &'a LoopEdge<T>>,
    band: Band,
) -> bool {
    let Some(by) = stretch_of(surface) else {
        return false;
    };
    edges.any(|e| by.edge(e, band).is_err())
}

/// The most that `x` is either way.
fn size(x: Interval) -> f64 {
    hi_or_refuse(x.abs())
}

/// The stretch that a spheroid is of its sphere; `None` for another surface.
fn stretch_of<T: Decide>(surface: &Surface<T>) -> Option<Stretch<T>> {
    match *surface {
        Surface::Spheroid { frame, radii } => Some(Stretch::of(frame, radii)),
        _ => None,
    }
}

/// An edge of a spheroid carried back to its sphere.
struct Section {
    carried: Carried<Interval>,
    /// Its circle's height over `a`, and its sweep `x·y′ − y·x′` over `a²`.
    height: Wave,
    sweep: Wave,
    /// The edge's own length, at most.
    own_length: Interval,
}

impl Stretch<Interval> {
    /// **`e` carried back as a plane section** ([`Round::of`]).
    ///
    /// # Errors
    ///
    /// The kind's refusal for an edge that is no conic;
    /// [`PropsError::OffSurface`] for one off the spheroid, and
    /// [`PropsError::Escalated`] in the band.
    #[expect(
        clippy::disallowed_methods,
        reason = "the image's axes, square to the band that the edge is on the spheroid to: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn section(self, e: &LoopEdge<Interval>, band: Band) -> Result<Section, PropsError> {
        let conic = e.carrier.conic().ok_or_else(unbuilt)?;
        let image = self.image(conic);
        let (nearest, farthest) = self.distance(&image);
        require_zero(
            RimRead::Fit,
            Margin::of(Interval::from_bounds(nearest, farthest)),
            band,
            Premise::OnSurface,
        )?;
        let round = Round::of(&image, self.center, image.radius());
        let (d, r, k) = (round.height, round.radius, self.axis.get());
        let along = [round.frame.axis(), round.frame.u_ref(), round.frame.v_ref()];
        let [n, u, v] = along.map(|axis| axis.dot(k));
        let (first, second) = conic.semi_diameters();
        let widest = first.norm_squared().max(second.norm_squared()).sqrt();
        Ok(Section {
            carried: self.read_as(e, &round, pt(0.0))?,
            height: Wave {
                at: d * n,
                cos: r * u,
                sin: r * v,
            },
            sweep: Wave {
                at: r.powi(2) * n,
                cos: -(d * r * u),
                sin: -(d * r * v),
            },
            own_length: widest * (e.t1 - e.t0),
        })
    }

    /// **How far a conic whose image is this stands from the spheroid**, its
    /// farthest point's distance from below and from above: `½(|x|² − 1)`
    /// over the rate that it grows at along the spheroid's normal, as a
    /// parallel's is ([`Stretch::stand_off`]), to first order.
    ///
    /// The whole conic is asked, past the edge's own arc, since one circle is
    /// read for all of it ([`Round::of`]).
    ///
    /// Both vary along it, so the upper side is read arc by arc, the
    /// farthest halved until it is within a thirty-second of the lower, or is
    /// of rounding.
    fn distance(self, image: &Image<Interval>) -> (f64, f64) {
        let Image { c, p, q, .. } = *image;
        let (one, two, k) = (pt(1.0), pt(2.0), self.axis.get());
        let steep = (one / self.ratio()).powi(2);
        let (pp, qq) = (p.norm_squared(), q.norm_squared());
        // `|x|² − 1` as a constant, a turn's two terms and a half turn's.
        let level = c.norm_squared() + (pp + qq) / two - one;
        let (by_cos, by_sin) = (two * c.dot(p), two * c.dot(q));
        let (by_two_cos, by_two_sin) = ((pp - qq) / two, p.dot(q));
        let base = (one, pt(0.0));
        let half = self.radius.get() / two;
        let at = |(cos, sin): (Interval, Interval)| {
            let off = level
                + by_cos * cos
                + by_sin * sin
                + by_two_cos * (one - two * sin.powi(2))
                + by_two_sin * (two * cos * sin);
            let height = c.dot(k) + p.dot(k) * cos + q.dot(k) * sin;
            let sin_sq = height.powi(2).min(one);
            half * off.abs() / (one - sin_sq + sin_sq * steep).sqrt()
        };
        let over = |x: f64, h: f64| {
            let (cos, sin) = trig_at(base, x);
            let arc = rotate(cos, sin, spread_cos(h), spread_sin(h));
            (hi_or_refuse(at(arc)), lo_or_refuse(at((cos, sin))))
        };
        let mut arcs = Vec::with_capacity(ARCS);
        let mut nearest = 0.0_f64;
        let mut read = |arcs: &mut Vec<(f64, f64, f64)>, x: f64, h: f64| {
            let (farthest, seen) = over(x, h);
            nearest = nearest.max(seen);
            arcs.push((farthest, x, h));
            nearest
        };
        let eighth = core::f64::consts::FRAC_PI_8;
        for k in 0..8 {
            read(&mut arcs, f64::from(2 * k + 1) * eighth, eighth);
        }
        let floor = SETTLED * hi_or_refuse(self.radius.get());
        let mut lower = 0.0;
        loop {
            let far = (0..arcs.len()).max_by(|&a, &b| arcs[a].0.total_cmp(&arcs[b].0));
            let Some((far, (farthest, x, h))) = far.map(|far| (far, arcs[far])) else {
                return (f64::NAN, f64::NAN);
            };
            let near_enough = farthest <= (1.03125 * lower).max(floor);
            if near_enough || !farthest.is_finite() || arcs.len() >= ARCS {
                return (lower, farthest);
            }
            arcs.swap_remove(far);
            let h = 0.5 * h;
            read(&mut arcs, x - h, h);
            lower = read(&mut arcs, x + h, h);
        }
    }
}

/// `∫ω` over an edge in its traversal's direction, the panels it reads
/// counted in `read`.
fn over(ratio: Interval, section: &Section, read: &mut usize) -> Result<Interval, PropsError> {
    let e = &section.carried.edge;
    let unsettled = || PropsError::QuadratureUnsupported {
        what: "a spheroid face's area, for an edge whose integral the most panels that an edge \
               is given do not read to its rounding",
    };
    let sweep = section.sweep;
    let widest = size(sweep.at) + size(sweep.cos) + size(sweep.sin);
    let largest = pt(widest) * ratio.max(pt(1.0));
    let (t0, t1) = (mid(e.t0), mid(e.t1));
    let settle = SETTLED * hi_or_refuse(largest);
    let sum = integral(
        ratio,
        (&section.height, &sweep),
        (t0, t1),
        settle,
        (PANELS, read),
    )
    .ok_or_else(unsettled)?;
    // The span's ends are read at their middles, the integrand being at most
    // the sweep times `|κ − 1|`.
    let ends = pt(size(e.t0 - pt(t0))) + pt(size(e.t1 - pt(t1)));
    let sum = sum + largest * ends * Interval::from_bounds(-1.0, 1.0);
    Ok(if e.forward { sum } else { -sum })
}

/// **The certified flux about `centre` and the area of a spheroid face**
/// whose edges are plane sections (the module docs), over a
/// [`RoundWindow`]. The rule settles each edge to its rounding in one
/// pass, so every round is one and the lane is at its floor.
///
/// # Errors
///
/// [`PropsError::KindUnbuilt`] for an edge that is no conic;
/// [`PropsError::QuadratureUnsupported`] for one that the panels do not
/// settle; and as [`super::super::curved_face_holding`] of a sphere's face.
#[allow(clippy::too_many_arguments)]
pub fn spheroid_face_rounds<T: Decide>(
    surface: &Surface<Interval>,
    loops: &[&[LoopEdge<Interval>]],
    held: &[Point3<Interval>],
    sense: crate::FaceSense,
    centre: Point3<Interval>,
    band: Band,
    window: RoundWindow,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let Some(by) = stretch_of(surface) else {
        return Err(PropsError::Defect {
            what: "a spheroid's lane given a face on another surface",
        });
    };
    let mut sections = Vec::with_capacity(loops.len());
    for edges in loops {
        by.closed(edges, band)?;
        let edges = with_vertices(edges);
        let read: Result<Vec<_>, _> = edges.iter().map(|e| by.section(e, band)).collect();
        sections.push(read?);
    }
    let cost = |_| 0;
    let mut run = Run::enter(window, &cost);
    let ratio = by.ratio();
    let (mut sum, mut perimeter) = (pt(0.0), pt(0.0));
    for section in sections.iter().flatten() {
        let mut panels = 0;
        let part = over(ratio, section, &mut panels);
        run.charge_entry(panels * W_PANEL);
        sum = sum + part?;
        perimeter = perimeter + section.own_length;
    }
    let carried = |lp: Vec<Section>| lp.into_iter().map(|s| s.carried).collect();
    let image = by.on_sphere(sections.into_iter().map(carried).collect(), held);
    let region = image.region(sense, band)?;
    let mut pairs = 0;
    let apart = image.edges_apart(band, &mut pairs);
    run.charge_entry(pairs * W_PAIR);
    apart?;
    let sum = sum + image.joins(&region).sum;
    let slack = by.slack(image.strips);
    let area =
        whole_mean(ratio) * region.area - by.radius.get().powi(2) * sense.signed(sum) + slack.area;
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let vector_area = loops_vector_area(loops, anchor.lever)?;
    let flux = anchor.from(centre).dot(vector_area) + ratio * region.shape_term + slack.flux;
    let bounds = FaceCutBounds { flux, area };

    let round = run.first();
    let (stop, accepted) = run.ask(round, bounds, 0.0, AreaRounds::Held, accept, || {
        face_extent::<T>(area, hi_or_refuse(perimeter), band)
    })?;
    run.exit(round, stop, accepted, bounds)
        .ok_or(PropsError::Defect {
            what: "a lane at its floor was asked for another round",
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom::Curve3;
    use geom::Frame;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Size, Tol, Vec3};

    /// **How far a conic stands off is its farthest point's distance**, from
    /// below and from above: a section aslant and a parallel, each moved a
    /// part of the band along the axis, against `|f|/|∇f|` of the spheroid's
    /// equation `f` at four thousand of its points. The upper side is within
    /// a twentieth of it, however slender the spheroid.
    ///
    /// Mutants: the upper side for the lower; the upper side at the least
    /// rate that any place has; at the places seen alone.
    #[test]
    fn a_conics_distance_is_its_farthest_points() {
        let axes = [(0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)];
        let [z, x, y] = axes.map(|(x, y, z)| Vec3::new(pt(x), pt(y), pt(z)));
        for polar in [0.01, 0.1, 1.5, 100.0] {
            #[allow(clippy::disallowed_methods)]
            let frame = Frame::new(Point3::origin(), z, x);
            let radii = geom::SpheroidRadii::fixture(pt(1.0), pt(polar), Tol::witness());
            let by = Stretch::of(frame, radii);
            for (tilt, d, off) in [
                (0.7_f64, 0.3_f64, 5e-10),
                (1.2, 0.2, 9e-10),
                (0.0, 0.9, 9e-10),
            ] {
                let ((sin, cos), r) = (tilt.sin_cos(), (1.0 - d * d).sqrt());
                let up = d * cos + off / polar;
                let image = Image {
                    n: Vec3::zero(),
                    c: x * pt(d * sin) + z * pt(up),
                    p: x * pt(r * cos) - z * pt(r * sin),
                    q: y * pt(r),
                };
                let (nearest, farthest) = by.distance(&image);
                let most = (0..4096)
                    .map(|k| {
                        let (st, ct) = (f64::from(k) * core::f64::consts::TAU / 4096.0).sin_cos();
                        let (px, py) = (d * sin + r * cos * ct, r * st);
                        let pz = d * cos - r * sin * ct;
                        // `f` is 0 before the move, and changes by this.
                        let f = (2.0 * pz + off / polar) * off / polar;
                        0.5 * f.abs() / (px * px + py * py + (pz / polar).powi(2)).sqrt()
                    })
                    .fold(0.0, f64::max);
                let name = format!("{polar} {tilt}: [{nearest:e}, {farthest:e}] of {most:e}");
                let rounding = 1e-15 / f64::min(polar, 1.0);
                assert!(nearest <= most * (1.0 + 1e-5) + rounding, "{name}");
                assert!(farthest >= most - rounding, "{name}");
                assert!(farthest <= most * 1.05 + rounding, "{name}");
            }
        }
    }

    /// **An edge whose ends are known to a box holds its integral at every
    /// end in it**: a section aslant of an oblate and a prolate spheroid,
    /// over a tenth of a turn, its far end anywhere in a box.
    ///
    /// Mutant: the span's ends read at their middles and no more.
    #[test]
    fn an_edge_with_a_box_for_an_end_holds_every_end() {
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        for polar in [0.1, 10.0] {
            let axes = [(0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)];
            let [z, x, y] = axes.map(|(x, y, z)| Vec3::new(pt(x), pt(y), pt(z)));
            #[allow(clippy::disallowed_methods)]
            let frame = Frame::new(Point3::origin(), z, x);
            let radii = geom::SpheroidRadii::fixture(pt(1.0), pt(polar), Tol::witness());
            let by = Stretch::of(frame, radii);
            // Through the centre, its axis leaning `(0.6, 0.8)`.
            let across = x * pt(0.8) - z * pt(0.6 * polar);
            let long = across.norm();
            #[allow(clippy::disallowed_methods)]
            let of = Frame::new(Point3::origin(), across.cross(y), across);
            let carrier = geom::Ellipse::new(of, Size::fixture(long), Size::fixture(pt(1.0)));
            let edge = |t1: Interval| {
                LoopEdge::hand_built(Curve3::Ellipse(carrier), pt(0.2), t1, true, 0, 1)
            };
            let read = |t1| {
                let section = by.section(&edge(t1), band).unwrap();
                over(by.ratio(), &section, &mut 0).unwrap()
            };
            let whole = read(Interval::from_bounds(0.799, 0.801));
            for t1 in [0.799, 0.8, 0.801] {
                let at = read(pt(t1));
                assert!(
                    whole.lo() <= at.lo() && at.hi() <= whole.hi(),
                    "{t1}: {whole:?} {at:?}"
                );
            }
        }
    }
}
