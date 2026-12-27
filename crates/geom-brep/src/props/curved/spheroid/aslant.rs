//! **A spheroid face of any plane sections, enclosed**: the form of
//! [`OnSphere::over_the_poles`](super::OnSphere) with every edge's integral
//! read by the certified rule ([`crate::props::quad`]'s `spheroid_rim`), and
//! the volume by the sphere's own closed form.
//!
//! **One rule for every edge.** A parallel, a meridian and an edge aslant
//! are read alike, so nothing here decides which an edge is: a meridian's
//! integral encloses zero. Which door a face goes through
//! ([`reads_by_quadrature`]) is a choice of method and never of its measure.
//!
//! **What an edge off the spheroid adds.** An edge within ε of the surface
//! is no plane section of it exactly. The face's boundary is then its image
//! on the sphere, radially, and what the circle and the integral read of
//! the carrier itself is that far from it: at most [`Section::stray`] along
//! its length, which the enclosures of the area and of the flux both hold
//! ([`Stretch::slack`]). The closed form's edges are within ε of a parallel
//! or a meridian alike, and its enclosures hold that the same way
//! ([`Stretch::strip`]).

use geom::{Circle, Curve3, Frame, Surface};
use geom_core::interval::Interval;
use geom_core::{Band, Decide, Margin, Point3, Real, Size, Vec3};

use super::super::loops_vector_area;
use super::super::{Premise, RimRead, require_zero, spheroid_mean_stretch};
use super::{OnSphere, Stretch, unbuilt};
use crate::props::bracket::{hi_or_refuse, lo_or_refuse, mid, pt};
use crate::props::quad::spheroid_rim::{Wave, integral};
use crate::props::quad::{
    Accept, AreaRounds, FaceCutBounds, LaneRun, RoundWindow, Run, face_extent,
};
use crate::props::{LoopEdge, PropsError, loops_anchor};

/// The most panels one edge is read by. A whole circle takes some 220 at
/// 100:1.
// work-bound: cap — an edge that these do not settle is refused by its kind
const PANELS: usize = 1024;

/// Weight of one panel, in [`crate::props::quad::KERNEL_QUESTION_WORK`]'s
/// unit, where ten are 9.1 µs: it takes some 215 µs in release.
// work-bound: unspendable — no loop: what a panel is charged
const W_PANEL: usize = 236;

/// A panel's remainder over its length, of the integrand's size.
const SETTLED: f64 = 1e-14;

/// **Whether a spheroid face is read by the certified quadrature**
/// ([`spheroid_face_rounds`]): where an edge of it is not decided a parallel
/// or a meridian, which the closed form reads. One in the band of either is
/// read by the quadrature, which is right for both. `false` on every other
/// kind of surface.
pub fn reads_by_quadrature<'a, T: Decide + 'a>(
    surface: &Surface<T>,
    mut edges: impl Iterator<Item = &'a LoopEdge<T>>,
    band: Band,
) -> bool {
    let Some(by) = stretch_of(surface) else {
        return false;
    };
    edges.any(|e| {
        matches!(
            by.edge(e, band),
            Err(PropsError::NotIsoRectangle { .. } | PropsError::Escalated { .. })
        )
    })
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
    /// Its image's circle.
    edge: LoopEdge<Interval>,
    /// Its image's height over `a`, and its sweep `x·y′ − y·x′` over `a²`.
    height: Wave,
    sweep: Wave,
    /// How far its image stands from the sphere and from the circle at
    /// most, over `a`.
    stray: f64,
    /// Its image's length over `a`, and its own length, at most.
    length: f64,
    own_length: f64,
}

/// **A conic edge's image** over the sphere's radius: its centre's offset
/// from the sphere's and its semi-diameters.
struct Image<T: Real> {
    c: Vec3<T>,
    p: Vec3<T>,
    q: Vec3<T>,
}

impl<T: Real> Image<T> {
    /// `|x|² − 1` along it is `level + 2c·p·cos t + 2c·q·sin t + (|p|² −
    /// |q|²)/2·cos 2t + p·q·sin 2t`: its five coefficients.
    fn off_the_sphere(&self) -> [T; 5] {
        let Self { c, p, q } = *self;
        let (pp, qq, half) = (p.norm_squared(), q.norm_squared(), T::from_f64(0.5));
        let two = T::from_f64(2.0);
        [
            c.norm_squared() + (pp + qq) * half - T::one(),
            two * c.dot(p),
            two * c.dot(q),
            (pp - qq) * half,
            p.dot(q),
        ]
    }

    /// How far it stands at most from the circle about its own centre of
    /// this frame and radius, point for point.
    fn off_the_circle(&self, frame: &Frame<T>, radius: T) -> T {
        let apart = |from: Vec3<T>, to| (from * radius - to).norm_squared();
        (apart(frame.u_ref(), self.p) + apart(frame.v_ref(), self.q)).sqrt()
    }
}

/// The most that a sum of waves of these coefficients is: a constant, a
/// turn's two and a half turn's two.
fn most<T: Real>([level, cos, sin, cos_two, sin_two]: &[T; 5]) -> T {
    let wave = |cos: &T, sin: &T| (cos.powi(2) + sin.powi(2)).sqrt();
    level.abs() + wave(cos, sin) + wave(cos_two, sin_two)
}

/// How far a point stands from the unit sphere whose `|x|² − 1` is at most
/// `off` either way: `1 − √(1 − off)` at most.
fn from_the_sphere<T: Real>(off: T) -> T {
    off / (T::from_f64(2.0) - off)
}

/// **What the enclosures of a face's area and flux hold for a boundary off
/// its spheroid** ([`Stretch::slack`]).
pub(super) struct Slack<T> {
    pub(super) area: T,
    pub(super) flux: T,
}

impl<T: Decide> Stretch<T> {
    /// The image of a conic edge.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre, whose image is the carried circle's: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn image(self, conic: &dyn geom::Conic<T>) -> Image<T> {
        let a = self.radius.get();
        let (first, second) = conic.semi_diameters();
        Image {
            c: self.back(conic.frame().origin() - self.center) / a,
            p: self.back(first) / a,
            q: self.back(second) / a,
        }
    }

    /// **How far an edge of the closed forms stands from the circle `image`
    /// that they read for it, times its length**, over `a²`: the far side of
    /// the decision that it is a parallel or a meridian.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub(super) fn strip(self, own: &LoopEdge<T>, image: &LoopEdge<T>) -> T {
        let (Some(conic), Curve3::Circle(circle)) = (own.carrier.conic(), &image.carrier) else {
            return T::zero();
        };
        let of = self.image(conic);
        let radius = circle.radius() / self.radius.get();
        let stray = from_the_sphere(most(&of.off_the_sphere()))
            + of.off_the_circle(&circle.frame(), radius);
        stray * radius * (own.t1 - own.t0)
    }

    /// **What a boundary whose edges' strips sum to `strips` moves the area
    /// and the flux by, at most** ([`Real::left_out`]: nothing at a scalar
    /// that states no bound).
    ///
    /// The form's rate across the sphere is at most `√(1 − s²)·(2|G| +
    /// |s·G′|)`. `|G| ≤ |κ − 1|`, both of its means being between `1` and
    /// `κ`. Its slope is `−(m′ + G)/(1 + s)`, and `m′ = (m − w)/(1 − s)`,
    /// where `|m − w| ≤ |w − 1| = |κ² − 1|·(1 − s²)/(1 + w)`; with `w` at
    /// least `κ·√(1 − s²)` on a prolate spheroid and `κ` on an oblate one,
    /// `√(1 − s²)·|m′| ≤ |κ − 1|·(1 + s)`. So the rate is at most `4·|κ −
    /// 1|`, and nothing at equal radii. The sphere face's area moves by the
    /// strip between, at `M ≤ max(1, κ)`, and its cone by that at an arm of
    /// `2a`.
    pub(super) fn slack(self, strips: T) -> Slack<T> {
        let (a, ratio) = (self.radius.get(), self.ratio());
        let square = a.powi(2) * strips;
        Slack {
            area: ((T::from_f64(4.0) * (ratio - T::one()).abs() + ratio.max(T::one())) * square)
                .left_out(),
            flux: (T::from_f64(2.0) * ratio * a * square).left_out(),
        }
    }
}

impl Stretch<Interval> {
    /// **`e` carried back as a plane section**: a conic whose image has
    /// semi-diameters square to one another and as long, at the same
    /// parameter.
    ///
    /// # Errors
    ///
    /// The kind's refusal for an edge that is no conic;
    /// [`PropsError::OffSurface`] for one off the spheroid, and
    /// [`PropsError::Escalated`] in the band.
    #[expect(
        clippy::disallowed_methods,
        reason = "the image circle's frame, whose axes are square to the band that the edge is on the spheroid to: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn section(self, e: &LoopEdge<Interval>, band: Band) -> Result<Section, PropsError> {
        let conic = e.carrier.conic().ok_or_else(unbuilt)?;
        let (k, a) = (self.axis.get(), self.radius.get());
        let own = conic.semi_diameters();
        let image = self.image(conic);
        let Image { c, p, q } = image;
        let (two, terms) = (pt(2.0), image.off_the_sphere());
        let off = most(&terms);
        let height = Wave {
            at: c.dot(k),
            cos: p.dot(k),
            sin: q.dot(k),
        };
        self.on_the_spheroid(off, &terms, &height, band)?;

        let radius = ((p.norm_squared() + q.norm_squared()) / two).sqrt();
        let frame = Frame::new(self.center + c * a, p.cross(q), p);
        let apart = image.off_the_circle(&frame, radius);
        let turn = pt(size(e.t1 - e.t0));
        let edge = LoopEdge {
            carrier: Curve3::Circle(Circle::new(
                frame,
                Size::new(radius * a).map_err(|_| PropsError::DegenerateFace)?,
            )),
            vertices: e.vertices.as_ref().map(|v| v.moved(|x| self.point(x))),
            ..e.clone()
        };
        let widest = own.0.norm_squared().max(own.1.norm_squared()).sqrt();
        Ok(Section {
            edge,
            height,
            sweep: Wave {
                at: p.cross(q).dot(k),
                cos: c.cross(q).dot(k),
                sin: -c.cross(p).dot(k),
            },
            stray: hi_or_refuse(from_the_sphere(off) + apart),
            length: hi_or_refuse(pt(size(radius)) * turn),
            own_length: hi_or_refuse(widest * turn),
        })
    }

    /// Whether a section whose image's `|x|² − 1` is at most `off`, and has
    /// these `terms`, is on the spheroid to the band: that over the rate it
    /// grows at along the spheroid's normal, the least over the image's
    /// heights.
    fn on_the_spheroid(
        self,
        off: Interval,
        terms: &[Interval; 5],
        height: &Wave,
        band: Band,
    ) -> Result<(), PropsError> {
        let one = pt(1.0);
        let steep = (one / self.ratio()).powi(2);
        let reach = (height.cos.powi(2) + height.sin.powi(2)).sqrt();
        let rate = |s: Interval| {
            let s = s.powi(2).min(one);
            (one - s + s * steep).sqrt()
        };
        // The rate is monotone in `|s|`, so least at one end of the heights.
        let far = height.at.abs() + reach;
        let near = (height.at.abs() - reach).max(pt(0.0));
        let (least, most) = (rate(near).min(rate(far)), rate(near).max(rate(far)));
        let [level, by_cos, by_sin, by_two, _] = *terms;
        let seen = [
            level + by_cos + by_two,
            level - by_cos + by_two,
            level + by_sin - by_two,
            level - by_sin - by_two,
        ]
        .into_iter()
        .fold(pt(0.0), |most, at| most.max(at.abs()));
        let half = self.radius.get() / pt(2.0);
        let (lo, hi) = (seen * half / most, off * half / least);
        require_zero(
            RimRead::Fit,
            Margin::of(Interval::from_bounds(lo_or_refuse(lo), hi_or_refuse(hi))),
            band,
            Premise::OnSurface,
        )
    }
}

/// `∫ω` over an edge in its traversal's direction, and the panels it read.
fn over(ratio: Interval, section: &Section) -> Result<(Interval, usize), PropsError> {
    let e = &section.edge;
    let unsettled = || PropsError::QuadratureUnsupported {
        what: "a spheroid's edge whose area integral the panels do not settle",
    };
    let sweep = section.sweep;
    let widest = size(sweep.at) + size(sweep.cos) + size(sweep.sin);
    let largest = pt(widest) * ratio.max(pt(1.0));
    let (t0, t1) = (mid(e.t0), mid(e.t1));
    let settle = SETTLED * hi_or_refuse(largest);
    let (sum, read) =
        integral(ratio, &section.height, &sweep, (t0, t1), settle, PANELS).ok_or_else(unsettled)?;
    // The span's ends are read at their middles, the integrand being at most
    // the sweep times `|κ − 1|`.
    let ends = pt(size(e.t0 - pt(t0))) + pt(size(e.t1 - pt(t1)));
    let sum = sum + largest * ends * Interval::from_bounds(-1.0, 1.0);
    Ok((if e.forward { sum } else { -sum }, read))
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
        let read: Result<Vec<_>, _> = edges.iter().map(|e| by.section(e, band)).collect();
        sections.push(read?);
    }
    let image = OnSphere {
        by,
        loops: sections
            .iter()
            .map(|lp| lp.iter().map(|s| s.edge.clone()).collect())
            .collect(),
        held: held.iter().map(|&p| by.held(p)).collect(),
    };
    let region = image.region(sense, band)?;

    let (a, ratio) = (by.radius.get(), by.ratio());
    let whole = spheroid_mean_stretch(ratio, (pt(0.0), pt(1.0)), (pt(1.0), pt(0.0)));
    let (mut sum, mut stray, mut perimeter) = (pt(0.0), pt(0.0), pt(0.0));
    let mut panels = 0;
    for section in sections.iter().flatten() {
        let (part, read) = over(ratio, section)?;
        sum = sum + part;
        panels += read;
        stray = stray + pt(section.stray) * pt(section.length);
        perimeter = perimeter + pt(section.own_length);
    }
    let slack = by.slack(stray);
    let area = whole * region.area - a.powi(2) * sense.signed(sum) + slack.area;
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let vector_area = loops_vector_area(loops, anchor.lever)?;
    let flux = anchor.from(centre).dot(vector_area) + ratio * region.shape_term + slack.flux;
    let bounds = FaceCutBounds { flux, area };

    let cost = |_| 0;
    let mut run = Run::enter(window, &cost);
    run.charge_entry(panels * W_PANEL);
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
    use geom_core::Tol;
    use geom_core::test_support::RawEnds as _;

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
                over(by.ratio(), &by.section(&edge(t1), band).unwrap())
                    .unwrap()
                    .0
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
