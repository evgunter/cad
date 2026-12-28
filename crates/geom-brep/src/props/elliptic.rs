//! **An elliptic cylinder's face**, its flux and its area over every loop,
//! its boundary rulings and plane sections ([`face`]).
//!
//! On the wall `S(u, v) = o + û·a·cos u + v̂·b·sin u + k·v`, `u` the
//! eccentric anomaly, the area vector is `n dA = (û·b·cos u + v̂·a·sin u)
//! du dv`, so `S·n dA = a·b du dv` about a point of the axis. The wall is
//! the circular cylinder stretched along `v̂`, and a flux about a point is
//! three times a volume, which the stretch scales by its determinant: the
//! formulas are the circular cylinder's (`super::curved`), with `a·b` for
//! `R²` and the eccentric anomaly for the azimuth.
//!
//! **Every edge read here is exact on the chart**, and a face with another
//! kind of edge, a spline's or a spiric's, is the quadrature lane's
//! ([`PropsError::Unimplemented`]). A plane section of the wall, the
//! ellipses and the circles among them, runs `u` at `±1` of its own
//! parameter, and its height is `h + P·cos u + Q·sin u`
//! ([`crate::pcurve_cache::chart_pcurve_over`] certifies the edge and says
//! which way it turns); a ruling holds `u`. So `∮ F(v) du` over the
//! boundary is elementary for the flux, which is linear in `v`, and an
//! oblique cut needs no quadrature.
//!
//! **The area is not elementary.** `dA = w(u) du dv` with `w` the section's
//! own speed, so it is the section's arc length weighed by the heights
//! ([`geom::EllipseArc`]), an elliptic integral, which an enclosure
//! encloses and every other scalar reads to rounding. It decides the
//! face's side and extent, metered by the boundary's length.

use geom::{Curve3, EllipseArc, Frame, SectionAxes, Surface};
use geom_core::{Band, Decide, Point3, Real, Vec3};

use super::closure::{self, ChartLoop, EdgeTurn, Joint, turn_about, turn_arms};
use super::curved::{
    FaceRead, MaterialSign, chart_area_side, loops_vector_area, require_ellipse_span,
    require_holes_wound_against, require_rim_span,
};
use super::{FaceContribution, LoopEdge, PropsCheck, PropsError};
use crate::pcurve_cache::{Channel, IncidenceRead, Pcurve, PcurveCertifyError, chart_pcurve_over};
use crate::recourse::RefusedArm;

/// A plane section's height as a function of the eccentric anomaly past
/// some direction: `rise + cos·cos δ + sin·sin δ`, about the face's
/// anchor.
#[derive(Clone, Copy)]
struct Height<T> {
    rise: T,
    cos: T,
    sin: T,
}

/// One plane section of the boundary, in its traversal.
struct Section<T: Real> {
    /// The signed turn of the eccentric anomaly.
    turn: T,
    /// Its two ends' cosine and sine of the eccentric anomaly.
    ends: [(T, T); 2],
    /// Its height over the section's own axes.
    height: Height<T>,
}

/// A face's boundary on the chart: every plane section of every loop, and
/// each loop's own signed area and boundary length.
struct Boundary<T: Real> {
    sections: Vec<Section<T>>,
    area: T,
    length: T,
}

/// The wall's frame and section, and what its boundary reads of them.
struct Wall<'a, T: Real> {
    frame: &'a Frame<T>,
    section: SectionAxes<T>,
}

impl<T: Decide> Wall<'_, T> {
    /// A point's offset from the axis, its two components over the
    /// section's semi-axes: on the wall, the cosine and sine of its
    /// eccentric anomaly.
    fn scaled(&self, p: Point3<T>) -> (T, T) {
        self.section.unit_of(self.frame, p - self.frame.origin())
    }

    /// [`Self::scaled`] as a vector square to the axis.
    fn arm(&self, p: Point3<T>) -> Vec3<T> {
        let (c, s) = self.scaled(p);
        self.frame.u_ref() * c + self.frame.v_ref() * s
    }

    /// [`Self::scaled`] taken to unit length.
    fn unit(&self, p: Point3<T>) -> (T, T) {
        let (c, s) = self.scaled(p);
        let r = (c.powi(2) + s.powi(2)).sqrt();
        (c / r, s / r)
    }

    /// The section's speed at a point of the wall: how far a unit of the
    /// eccentric anomaly moves it.
    fn speed(&self, p: Point3<T>) -> T {
        let (c, s) = self.unit(p);
        ((self.section.semi_u() * s).powi(2) + (self.section.semi_v() * c).powi(2)).sqrt()
    }
}

/// **The refusal of an edge this reading does not take**, from its image's:
/// an edge decided off the wall is a contradiction, a reading in band
/// escalates, and an edge on the wall that is neither a ruling nor a plane
/// section is outside this inventory.
fn refused(e: &PcurveCertifyError) -> PropsError {
    let what = "an edge of an elliptic cylinder's face that is neither a ruling nor a plane \
                section";
    let incidence = IncidenceRead::of(e);
    let undecided = |arm: RefusedArm<'_>| match arm {
        RefusedArm::Undecided(cause) => Some(*cause),
        _ => None,
    };
    if let Some(cause) = incidence.as_ref().and_then(|read| undecided(read.arm())) {
        return PropsError::Escalated {
            cause,
            check: PropsCheck::Exact,
        };
    }
    match (incidence, e) {
        (Some(IncidenceRead::Off(_)), _) => PropsError::OffSurface {
            what: "an elliptic cylinder's boundary edge",
        },
        (_, PcurveCertifyError::Escalated { cause, .. }) => PropsError::Escalated {
            cause: *cause,
            check: PropsCheck::Inventory,
        },
        _ => PropsError::NotIsoRectangle { what },
    }
}

/// **A face's boundary, read on the chart**: each edge certified on the
/// wall as the ruling or the plane section it is, the loops closed and
/// wound as a face's boundary is ([`closure::closed_form_windings`]), and
/// every hole wound against the face.
fn boundary<T: Decide>(
    surface: &Surface<T>,
    wall: &Wall<'_, T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<Boundary<T>, PropsError> {
    let axis = wall.frame.axis();
    let anchor = super::loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    closure::require_axis_inside(wall.section.least(), band)?;
    let arc = EllipseArc::new(wall.section.semi_u(), wall.section.semi_v());
    let (pt, arr) = (|p: Point3<T>| [p.x, p.y, p.z], |v: Vec3<T>| [v.x, v.y, v.z]);
    let rise_of = |p: Point3<T>| {
        T::difference_dot(pt(p), pt(anchor.lever), arr(axis)) - anchor.offset.dot(axis)
    };
    let mut out = Boundary {
        sections: Vec::new(),
        area: T::zero(),
        length: T::zero(),
    };
    let mut per_loop = Vec::with_capacity(loops.len());
    let mut chart_loops: Vec<ChartLoop<T, 1>> = Vec::with_capacity(loops.len());
    for edges in loops {
        let (mut area, mut length) = (T::zero(), T::zero());
        let mut turns = Vec::with_capacity(edges.len());
        for e in edges.iter() {
            // A ruling or a plane section, by its kind: any other curve has a
            // projected image too, and the quadrature reads it.
            if e.carrier.conic().is_none() && !matches!(e.carrier, Curve3::Line(_)) {
                return Err(PropsError::Unimplemented);
            }
            let image = chart_pcurve_over(&e.carrier, e.t0, e.t1, surface, band)
                .map_err(|refusal| refused(&refusal))?;
            // How far the eccentric anomaly turns along the carrier. An edge
            // too short for its class to be shown has a projected image, which
            // is a plane section's or a ruling's like any other here.
            let turned = match &image {
                Pcurve::Harmonic {
                    u: Channel::Angle { winding, .. },
                    ..
                } => crate::pcurve_cache::angle_rate::<T>(*winding) * (e.t1 - e.t0),
                Pcurve::Projected(_) => image.eval(e.t1).x - image.eval(e.t0).x,
                _ => {
                    return Err(PropsError::NotIsoRectangle {
                        what: "an elliptic cylinder's edge with no closed image",
                    });
                }
            };
            let (start, end) = e.traversal_ends();
            let arms = (wall.arm(start), wall.arm(end));
            let lever = wall.section.greatest();
            let Some(conic) = e.carrier.conic() else {
                length = length + (end - start).norm();
                turns.push([EdgeTurn::short(axis, arms.0, arms.1, lever)]);
                continue;
            };
            match e.carrier {
                Curve3::Circle(circle) => require_rim_span(e, circle.radius(), band)?,
                _ => require_ellipse_span(e, band, |what| PropsError::SpanUncertified { what })?,
            };
            let sense = if e.forward { T::one() } else { -T::one() };
            let turn = turned * sense;
            // The stored turn carried to the ends' own directions about
            // the axis, which the certificate above holds within ε of it.
            let read = EdgeTurn::new(turn, turn_arms(axis, arms.0, arms.1), lever);
            turns.push([EdgeTurn::exact(read.sweep + read.miss, lever)]);
            // The section's height along the anomaly: its semi-diameters'
            // rises read against their directions about the axis, and the
            // constant from the start point itself, which no centre far
            // up the axis enters.
            let (a, b) = conic.semi_diameters();
            let (up_a, up_b) = (a.dot(axis), b.dot(axis));
            let along = |e: Vec3<T>, semi: T| (up_a * a.dot(e) + up_b * b.dot(e)) / semi;
            let cos = along(wall.frame.u_ref(), wall.section.semi_u());
            let sin = along(wall.frame.v_ref(), wall.section.semi_v());
            let ends = [wall.unit(start), wall.unit(end)];
            let height = Height {
                rise: rise_of(start) - cos * ends[0].0 - sin * ends[0].1,
                cos,
                sin,
            };
            let over = arc.over(ends[0], ends[1], turn);
            area = area - (height.rise * over.length + cos * over.cos + sin * over.sin);
            length = length + conic.speed_hi() * turn.abs();
            out.sections.push(Section { turn, ends, height });
        }
        let joints = edges
            .iter()
            .zip(edges.iter().cycle().skip(1))
            .map(|(e, next)| {
                let (p, q) = (e.traversal_ends().1, next.traversal_ends().0);
                Joint {
                    turn: [(turn_about(axis, wall.arm(p), wall.arm(q)), wall.speed(p))],
                    flat: (q - p).dot(axis),
                }
            })
            .collect();
        chart_loops.push(ChartLoop {
            edges: turns,
            joints,
        });
        out.area = out.area + area;
        out.length = out.length + length;
        per_loop.push((area, length));
    }
    let windings = closure::closed_form_windings(&chart_loops, band)?;
    // A ring that winds the wall is a band's rim and no hole; on a band
    // the first loop stored, where it does not wind, is one too.
    let winds = |i: usize| windings[i] != [0];
    let band_face = (1..per_loop.len()).any(winds);
    let holes: Vec<(T, T)> = (usize::from(!band_face)..per_loop.len())
        .filter(|&i| !winds(i))
        .map(|i| per_loop[i])
        .collect();
    if !holes.is_empty() {
        require_holes_wound_against(FaceRead::AreaSide, (out.area, out.length), &holes, band)?;
    }
    Ok(out)
}

/// **The face's flux and area over all its loops** (the module docs): the
/// flux about the world origin is `(p − 0)·A⃗ + ∫(x − p)·n dA`, `p` the
/// face's anchor and `A⃗` its boundary's vector area; its area is the
/// boundary's `∮ −(v − v_p)·w du`.
pub(super) fn face<T: Decide>(
    surface: &Surface<T>,
    frame: &Frame<T>,
    section: SectionAxes<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let wall = Wall { frame, section };
    let read = boundary(surface, &wall, loops, band)?;
    // A face of no width is refused rather than integrated.
    chart_area_side(read.area, read.length, band)?;
    let anchor = super::loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let va = loops_vector_area(loops, anchor.lever)?;
    let shape = shape(&wall, anchor.at(), &read.sections, va);
    Ok(FaceContribution {
        flux: anchor.from(Point3::origin()).dot(va) + shape,
        area: read.area.abs(),
    })
}

/// **The side the face's loops encode**: the sign of its signed area
/// ([`chart_area_side`]).
pub(super) fn material_sign<T: Decide>(
    surface: &Surface<T>,
    frame: &Frame<T>,
    section: SectionAxes<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    let read = boundary(surface, &Wall { frame, section }, loops, band)?;
    chart_area_side(read.area, read.length, band)
}

/// **The face's shape term about its anchor `p`**, `∫(x − p)·n dA`, as the
/// circular cylinder's (`curved::cylinder_shape`) under the stretch: with
/// `δ` the eccentric anomaly from `p`'s own direction and `d` its offset
/// from the wall's point there,
///
/// `S = a·b·∬(1 − cos δ) du dv − d·A⃗`,
///
/// the first of one sign over the face. By Green it is `−a·b·Σ ∫h(δ)·(1 −
/// cos δ) dδ` over the plane sections, `h` the section's height less the
/// anchor's, whose terms are read through `x − sin x`
/// ([`Real::less_sin`]) where a section stands wholly on the anchor's side
/// of the axis, so a wall spanning little of its ellipse keeps the digits
/// of its own bulge. An anchor within half the way to the wall reads the
/// plain `a·b·∬du dv − p⊥·A⃗`, whose integrand stays above half of `a·b`
/// and which needs no direction from the axis.
fn shape<T: Decide>(
    wall: &Wall<'_, T>,
    anchor: Point3<T>,
    sections: &[Section<T>],
    va: Vec3<T>,
) -> T {
    let two = T::from_f64(2.0);
    let (x, y) = wall.scaled(anchor);
    let out = (x.powi(2) + y.powi(2)).sqrt();
    // On the axis the far form goes unread but is still evaluated: the
    // first section's own direction stands for the anchor's there.
    let fallback = sections
        .first()
        .map_or((T::one(), T::zero()), |s| s.ends[0]);
    let pick = |near: T, far: T| out.select_le_zero(near, far);
    let dir = (pick(fallback.0, x / out), pick(fallback.1, y / out));
    let offset = wall.frame.u_ref() * (x * wall.section.semi_u())
        + wall.frame.v_ref() * (y * wall.section.semi_v());
    // `d`: the anchor's offset less the wall's point in its direction,
    // `(1 − 1/ρ)` of it, `ρ` its scaled distance from the axis.
    let off_wall = pick(
        T::zero(),
        (out.powi(2) - T::one()) / (out * (out + T::one())),
    );
    let (mut bulge, mut swept) = (T::zero(), T::zero());
    for s in sections {
        let Height { rise, cos, sin } = s.height;
        // In the section's own axes: the near form reads no direction of
        // the anchor's, which an anchor on the axis does not have.
        let [from, to] = s.ends;
        swept = swept - (rise * s.turn + cos * (to.1 - from.1) - sin * (to.0 - from.0));
        let [(c0, s0), (c1, s1)] = s
            .ends
            .map(|(c, s)| (c * dir.0 + s * dir.1, s * dir.0 - c * dir.1));
        // The height over the anchor's direction.
        let (p, q) = (cos * dir.0 + sin * dir.1, sin * dir.0 - cos * dir.1);
        // Wholly on the anchor's side: both ends in front and under a
        // half turn between them.
        let front = c0.min(c1).min(T::pi() - s.turn.abs());
        // atan2: turn — each end's angle from the anchor's, atan2(cross, dot)
        let (d0, d1) = (s0.atan2(c0), s1.atan2(c1));
        // `∫(1 − cos δ)` and `∫(1 − cos 2δ)·2`.
        let one = front.select_le_zero(s.turn - (s1 - s0), d1.less_sin() - d0.less_sin());
        let double = front.select_le_zero(
            two * s.turn - two * (s1 * c1 - s0 * c0),
            (two * d1).less_sin() - (two * d0).less_sin(),
        );
        // `∫(1 − cos δ)²`, and `∫sin δ·(1 − cos δ)`.
        let squared = two * one - double / T::from_f64(4.0);
        let versine = |c: T, s: T| c.select_le_zero(T::one() - c, s.powi(2) / (T::one() + c));
        let (h0, h1) = (versine(c0, s0), versine(c1, s1));
        let odd = (h1 - h0) * (h1 + h0) / two;
        bulge = bulge - ((rise + p) * one - p * squared + q * odd);
    }
    let area = wall.section.semi_u() * wall.section.semi_v();
    let far = area * bulge - offset.dot(va) * off_wall;
    let near = area * swept - offset.dot(va);
    (out + out - T::one()).select_le_zero(near, far)
}
