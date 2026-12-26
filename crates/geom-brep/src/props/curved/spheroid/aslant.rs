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
//! its length, which the enclosures of the area and of the flux both hold.

use geom::{Circle, Curve3, Frame, Surface};
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::{Band, Decide, Margin, Point3, Real, Size};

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
/// unit.
// work-bound: unspendable — no loop: what a panel is charged
const W_PANEL: usize = 200;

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
    let Surface::Spheroid { frame, radii } = *surface else {
        return false;
    };
    let by = Stretch::of(frame, radii);
    edges.any(|e| {
        matches!(
            by.edge(e, band),
            Err(PropsError::NotIsoRectangle { .. } | PropsError::Escalated { .. })
        )
    })
}

fn root(x: Interval) -> Interval {
    Certification::sqrt(x)
}

fn square(x: Interval) -> Interval {
    x.sqr()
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
        reason = "a conic's centre frame, whose image is the carried circle's, and that image's frame, whose axes are square to the band the edge is on the spheroid to: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn section(self, e: &LoopEdge<Interval>, band: Band) -> Result<Section, PropsError> {
        let conic = e.carrier.conic().ok_or_else(unbuilt)?;
        let (k, a) = (self.axis.get(), self.radius.get());
        let own = conic.semi_diameters();
        let origin = conic.frame().origin();
        let c = self.back(origin - self.center) / a;
        let (p, q) = (self.back(own.0) / a, self.back(own.1) / a);

        // `|x|² − 1` along the image is `level + 2c·p·cos t + 2c·q·sin t +
        // (|p|² − |q|²)/2·cos 2t + p·q·sin 2t`.
        let (pp, qq) = (p.norm_squared(), q.norm_squared());
        let two = pt(2.0);
        let level = c.norm_squared() + (pp + qq) / two - pt(1.0);
        let terms = [
            level,
            two * c.dot(p),
            two * c.dot(q),
            (pp - qq) / two,
            p.dot(q),
        ];
        let off = terms.iter().fold(pt(0.0), |sum, term| sum + pt(term.mag()));
        let height = Wave {
            at: c.dot(k),
            cos: p.dot(k),
            sin: q.dot(k),
        };
        self.on_the_spheroid(off, &terms, &height, band)?;

        let radius = root((pp + qq) / two);
        let frame = Frame::new(self.center + c * a, p.cross(q), p);
        let apart = |from: geom_core::Vec3<Interval>, to| (from * radius - to).norm_squared();
        let apart = root(apart(frame.u_ref(), p) + apart(frame.v_ref(), q));
        let turn = pt((e.t1 - e.t0).mag());
        let edge = LoopEdge {
            carrier: Curve3::Circle(Circle::new(
                frame,
                Size::new(radius * a).map_err(|_| PropsError::DegenerateFace)?,
            )),
            vertices: e.vertices.as_ref().map(|v| v.moved(|x| self.point(x))),
            ..e.clone()
        };
        let widest = root(own.0.norm_squared().max(own.1.norm_squared()));
        Ok(Section {
            edge,
            height,
            sweep: Wave {
                at: p.cross(q).dot(k),
                cos: c.cross(q).dot(k),
                sin: -c.cross(p).dot(k),
            },
            stray: hi_or_refuse(off + pt(apart.mag())),
            length: hi_or_refuse(pt(radius.mag()) * turn),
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
        let steep = square(one / self.ratio());
        let reach = root(square(height.cos) + square(height.sin));
        let rate = |s: Interval| {
            let s = square(s).min(one);
            root(one - s + s * steep)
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
    let widest = sweep.at.mag() + sweep.cos.mag() + sweep.sin.mag();
    let size = pt(widest) * ratio.max(pt(1.0));
    let (t0, t1) = (mid(e.t0), mid(e.t1));
    let settle = SETTLED * hi_or_refuse(size);
    let (sum, read) =
        integral(ratio, &section.height, &sweep, (t0, t1), settle, PANELS).ok_or_else(unsettled)?;
    // The span's ends are read at their middles, the integrand being at most
    // the sweep times `|κ − 1|`.
    let ends = pt((e.t0 - pt(t0)).mag()) + pt((e.t1 - pt(t1)).mag());
    let sum = sum + size * ends * Interval::from_bounds(-1.0, 1.0);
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
    let Surface::Spheroid { frame, radii } = *surface else {
        return Err(PropsError::Defect {
            what: "a spheroid's lane given a face on another surface",
        });
    };
    let by = Stretch::of(frame, radii);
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
    // What a boundary `stray` off, over its length, moves the two by. The
    // form's rate across the sphere is at most `√(1 − s²)·(2|G| + |s·G′|)`,
    // under `4·max(1, κ)` since `|G| ≤ |κ − 1|` and `√(1 − s²)·|G′| ≤
    // max(1, κ) + |κ − 1|`; the sphere face's area moves by the strip
    // between, at `M ≤ max(1, κ)`, and its cone by that at an arm of `2a`.
    let slack = stray * Interval::from_bounds(-1.0, 1.0);
    let area = whole * region.area - square(a) * sense.signed(sum)
        + square(a) * pt(5.0) * ratio.max(pt(1.0)) * slack;
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let vector_area = loops_vector_area(loops, anchor.lever)?;
    let flux = anchor.from(centre).dot(vector_area)
        + ratio * (region.shape_term + a * square(a) * pt(2.0) * slack);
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
