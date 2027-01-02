//! **How far a face runs along a direction from a vertex of its boundary**
//! ([`face_run`]): its first exit.

use geom::cover::ParamWindow;
use geom::{Conic as _, Curve3, Surface};
use geom_core::{Band, Decide, Point3, Real, Vec3, structure_ascends, structure_nonzero};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::live::{EdgeView, Proven};

/// **How far `face` runs from `vertex` along the unit `d`**, strictly
/// inside the face there and in its tangent plane of unit normal `n`: the
/// least distance at which the ray meets an edge of the face's boundary, seen
/// square to that plane, bounded from both sides. `None` where that is not
/// known: where the ray meets no edge of a torus or a spline, and where an edge
/// is not read ([`Meeting::NotRead`]) or not placed ahead of the vertex, clear of
/// the band, for every value it stands for: how far off that is says nothing of
/// the face.
///
/// **A run ends on the side of the face that the vertex sees.** A cylinder, a
/// cone, a sphere or a spheroid is seen as one sheet only as far as its normal
/// is square to the vertex's, its outline there, and folded past it: the far
/// side of a cylinder's rim is seen through every vertex of the near one,
/// though the face runs up its rulings from each. So an edge met where the
/// normal has turned past square is passed over. Where that leaves none, the
/// face runs to its outline, which is no nearer than its least radius of
/// curvature, and that is the run: the least anywhere on it, or on a cone at
/// the vertex, whose apex is no nearer. An edge on the outline can round to either
/// side of it. Met or passed over, the run is one that the face has: the near
/// side reaches the outline whichever way the ray goes, and no edge of it is
/// met beyond. *Not yet*: a curve met by its cover, as a spline and a spiric
/// are, bounds the run from the far side too
/// (`work/attempts/a-spline-edge-on-a-faces-far-side-shortens-its-run.md`), and
/// so does any edge of a torus or a spline, whose near side can lie in several
/// parts.
///
/// A line edge with an end at the vertex's point meets the ray there, and is passed
/// over there. One that runs along the ray, as another pass's can, is met at its
/// far end, where the face may end ([`Ray::leaves_along`]). The null edges that a
/// Boolean has hung at the point are passed over whole. The ends at the point are
/// those of the vertex's own point key and those at a vertex of `tied`, which the
/// caller has decided to be one point with it: a face that touches itself there
/// passes the point at each. Which edges the ray meets elsewhere is structure
/// ([`structure_ascends`]) and is decided against no band: one that some values
/// meet and some miss bounds the run from below and not from above, and a ray
/// through a corner of the boundary, or leaving by it, is bounded from below there.
pub(super) fn face_run<T: Decide>(
    body: &Body<T>,
    (face, n): (FaceKey, Vec3<T>),
    (vertex, tied): (VertexKey, &[VertexKey]),
    d: Vec3<T>,
    band: Band,
) -> Option<geom_brep::LeverBounds<T>> {
    let zero = T::zero();
    let ray = Ray {
        p: body.resolve_vertex_point(vertex, Proven),
        across: n.cross(d),
        d,
    };
    let surface = body.proven_face(face).expect_described();
    let clear = band.escalate_width().at::<T>();
    let one_outline = matches!(
        surface,
        Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
    );
    let one_sheet = one_outline || matches!(surface, Surface::Plane { .. });
    let normal = |q| geom_brep::implicit_gradient(surface, q);
    let folded = |q| structure_ascends(normal(q).dot(normal(ray.p)), zero);
    // The least the ray can run, the least of the meetings every value has,
    // and the farthest of those only some may have.
    let (mut least, mut met, mut farthest) = (None, None, None);
    // Whether an edge along the ray ends on it, which is no exit of its own.
    let mut ended = false;
    let keep = |held: &mut Option<T>, t: T, of: fn(T, T) -> T| {
        *held = Some(held.map_or(t, |x| of(x, t)));
    };
    for Side { edge, line, ends } in sides(body, face, (vertex, tied))? {
        let meeting = if line {
            ray.meets_line(ends, band)
        } else {
            ray.meets_curve(edge, ends, one_sheet)
        };
        let exits = match meeting {
            Meeting::NotRead => return None,
            Meeting::NotMet => continue,
            Meeting::Ends { along, at } => {
                if !(one_outline && folded(at)) {
                    keep(&mut least, along, T::min);
                    ended = true;
                }
                continue;
            }
            Meeting::At(exits) => exits,
        };
        for Exit {
            along,
            met: every,
            at,
        } in exits
        {
            let behind = one_outline && at.is_some_and(folded);
            if behind || structure_ascends(along.1, zero) {
                continue;
            }
            if !structure_ascends(clear, along.0) {
                return None;
            }
            keep(&mut least, along.0, T::min);
            if every {
                keep(&mut met, along.0, T::min);
            } else {
                keep(&mut farthest, along.1, T::max);
            }
        }
    }
    if least.is_none() && one_outline {
        let outline = geom_brep::min_radius_of_curvature(surface, ray.p);
        (least, met) = (Some(outline), Some(outline));
    }
    // Past such an end the face may go on to what every value meets.
    if ended {
        farthest = farthest.or(met);
    }
    geom_brep::LeverBounds::first_exit(least?, met, farthest)
}

/// **How far a plane face runs from the point of `vertex` along any direction
/// that it holds there**, bounded: no less than to the nearest edge that has no
/// end at the point, and no more than to the face's farthest point. It is what
/// is known of a corner's divider that lies where another pass at a vertex of
/// `tied` has ended the face, or along the tangent of a bent edge that leaves the
/// point: a side that reads alike at both is the face's, and one that does not is
/// refused. `None` for a face that is no plane, and where such an edge does not
/// read or lies within the band.
///
/// *Not yet*: a bent edge that leaves the point crosses the directions near its
/// own tangent sooner, and is not in the bound from below
/// (`work/attempts/a-bent-edge-ends-a-face-sooner-than-its-bounded-run-says.md`).
pub(super) fn bounded_run<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    (vertex, tied): (VertexKey, &[VertexKey]),
    band: Band,
) -> Option<geom_brep::LeverBounds<T>> {
    let Surface::Plane { .. } = body.proven_face(face).expect_described() else {
        return None;
    };
    let p = body.resolve_vertex_point(vertex, Proven);
    let mut nearest: Option<T> = None;
    for Side { edge, ends, .. } in sides(body, face, (vertex, tied))? {
        if ends.iter().any(|end| end.at_start) {
            continue;
        }
        let curve = edge.certified()?;
        let off = crate::cover::arc_nearest(curve.carrier(), curve.params(), p)?;
        nearest = Some(nearest.map_or(off, |x| x.min(off)));
    }
    let nearest = nearest?;
    if !structure_ascends(band.escalate_width().at::<T>(), nearest) {
        return None;
    }
    let farthest = crate::cover::face_reach_from(body, face, p, band).ok()?;
    geom_brep::LeverBounds::first_exit(nearest, None, Some(farthest.length()))
}

/// An edge of a face's boundary, whether it is a line, and its ends, which it runs
/// from the first of to the second.
struct Side<'b, T: Real> {
    edge: EdgeView<'b, T>,
    line: bool,
    ends: [End<T>; 2],
}

/// **`face`'s edges as the point of `vertex` sees them**: which end of each is at
/// that point, by its point key or as a vertex of `tied`. The null edges that a
/// Boolean has hung are left out, and a lone vertex, which bounds no part of the
/// face, holds none. `None` where the face or an edge does not resolve.
fn sides<'b, T: Decide>(
    body: &'b Body<T>,
    face: FaceKey,
    (vertex, tied): (VertexKey, &[VertexKey]),
) -> Option<Vec<Side<'b, T>>> {
    let at = body.resolve_vertex_point_key(vertex, Proven);
    let mut sides = Vec::new();
    for he in body.face(face)?.half_edges() {
        let half = body.resolve_half_edge(he, Proven);
        if crate::null::is_placeholder(body, half.edge) {
            continue;
        }
        let edge = body.proven_edge(half.edge);
        let ends = [edge.record().he_plus, edge.record().he_minus]
            .map(|he| body.half_edges.get(he).map(|half| half.start));
        let [Some(start), Some(end)] = ends else {
            return None;
        };
        sides.push(Side {
            edge,
            line: crate::census::edge_is_line(body, half.edge),
            ends: [start, end].map(|v| End {
                point: body.resolve_vertex_point(v, Proven),
                at_start: body.resolve_vertex_point_key(v, Proven) == at || tied.contains(&v),
            }),
        });
    }
    Some(sides)
}

/// Where an edge meets the line of a [`Ray`], ahead of its start or behind.
#[derive(Clone, Debug)]
enum Meeting<T: Real> {
    /// The edge is not read.
    NotRead,
    /// Nowhere, but at the ray's start where the edge leaves it.
    NotMet,
    /// The edge runs along the ray from its start, and ends there, `along` off.
    /// The face may end there too, or go on past: it bounds the run from below and
    /// says nothing of how far it goes at the most. A run that nothing else bounds
    /// is not known.
    Ends {
        along: T,
        at: Point3<T>,
    },
    At(Vec<Exit<T>>),
}

impl<T: Real> Meeting<T> {
    fn at(exits: Vec<Exit<T>>) -> Self {
        if exits.is_empty() {
            Self::NotMet
        } else {
            Self::At(exits)
        }
    }
}

/// A place where an edge can meet a ray's line.
#[derive(Clone, Copy, Debug)]
struct Exit<T: Real> {
    /// The nearest and the farthest it can be, from the ray's start.
    along: (T, T),
    /// Whether every value the ray and the edge stand for meets there, at the
    /// one place that the two of `along` are.
    met: bool,
    /// The edge's point there, where it is one.
    at: Option<Point3<T>>,
}

/// An end of an edge, and whether it is the ray's start.
#[derive(Clone, Copy, Debug)]
struct End<T: Real> {
    point: Point3<T>,
    at_start: bool,
}

/// A ray from `p` along the unit `d`, in a plane where `across` is the unit
/// square to it: what is read along it is seen square to that plane.
#[derive(Clone, Copy, Debug)]
struct Ray<T: Real> {
    p: Point3<T>,
    across: Vec3<T>,
    d: Vec3<T>,
}

/// How often a curved edge's window is halved at the most: until what may meet
/// the ray lies ahead of its start, and the farthest of it within twice the
/// nearest.
// work-bound: cap — a window that still reaches the ray's start is not read, and the run is `None`; one ahead of it is met no nearer than its cover, a looser bound that a further halving would tighten
const HALVED: u32 = 12;

impl<T: Decide> Ray<T> {
    /// The side of the ray's line that `q` is on, and how far along it.
    fn sees(&self, q: Point3<T>) -> (T, T) {
        let q = q - self.p;
        (q.dot(self.across), q.dot(self.d))
    }

    /// The line edge between `ends`.
    fn meets_line(&self, ends: [End<T>; 2], band: Band) -> Meeting<T> {
        match ends.map(|end| end.at_start) {
            [true, true] => return Meeting::NotMet,
            [true, false] => return self.leaves_along(ends[1].point, band),
            [false, true] => return self.leaves_along(ends[0].point, band),
            [false, false] => {}
        }
        let zero = T::zero();
        let [u, v] = ends.map(|end| end.point);
        let [(su, tu), (sv, tv)] = [u, v].map(|q| self.sees(q));
        let (left, right) = (su.min(sv), su.max(sv));
        if structure_ascends(zero, left) || structure_ascends(right, zero) {
            return Meeting::NotMet;
        }
        let ends = (tu.min(tv), tu.max(tv));
        // One that lies along the ray within the band leaves it at no one place:
        // rounding alone would say where.
        let zero_width = band.zero_width().at::<T>();
        let lies = [left.abs(), right.abs()].map(|s| structure_ascends(s, zero_width));
        let placed = structure_nonzero(sv - su) && lies != [true, true];
        let (along, at) = if placed {
            let t = ((tu * sv - tv * su) / (sv - su)).max(ends.0).min(ends.1);
            ((t, t), Some(u + (v - u) * (-su / (sv - su))))
        } else {
            (ends, None)
        };
        Meeting::At(vec![Exit {
            along,
            met: placed && structure_ascends(left, zero) && structure_ascends(zero, right),
            at,
        }])
    }

    /// **A line edge from the ray's start to `far`**, met at `far` where that lies
    /// on the ray within the band. The edges after it start there, and rounding can
    /// put them all to one side of the ray: this end then says alone that the face
    /// may end there ([`Meeting::Ends`]). Not met where `far` is clear of the ray, or is no
    /// farther than the band; not read where neither is so for every value.
    fn leaves_along(&self, far: Point3<T>, band: Band) -> Meeting<T> {
        let (side, along) = self.sees(far);
        let (zero, clear) = (band.zero_width().at::<T>(), band.escalate_width().at::<T>());
        if structure_ascends(clear, side.abs()) || structure_ascends(along, clear) {
            Meeting::NotMet
        } else if structure_ascends(side.abs(), zero) && structure_ascends(clear, along) {
            Meeting::Ends { along, at: far }
        } else {
            Meeting::NotRead
        }
    }

    /// A curved edge that runs from the first of `ends` to the second.
    fn meets_curve(
        &self,
        edge: EdgeView<'_, T>,
        [from, to]: [End<T>; 2],
        one_sheet: bool,
    ) -> Meeting<T> {
        let Some(curve) = edge.certified() else {
            return Meeting::NotRead;
        };
        let (t0, t1) = curve.params();
        // A conic leaves the ray's start where either end does.
        let turned = to.at_start && !from.at_start;
        let at = if turned { t1 } else { t0 };
        let jet = match curve.carrier() {
            Curve3::Circle(c) => Some((c.derivative_at(at), c.second_derivative_at(at))),
            Curve3::Ellipse(e) => Some((e.derivative_at(at), e.second_derivative_at(at))),
            Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) | Curve3::Spiric { .. } => {
                None
            }
        };
        if let Some((v, c)) = jet {
            let arc = Arc {
                v: if turned { -v } else { v },
                c,
                span: t1 - t0,
                ends: if turned { [to, from] } else { [from, to] },
            };
            let read = self.meets_conic(&arc, one_sheet);
            // One off the ray's start is unread where its plane is seen edge-on
            // along the ray, all on one side of it or on its line: its cover
            // tells which.
            let unread = matches!(read, Meeting::NotRead);
            if !unread || from.at_start || to.at_start {
                return read;
            }
        }
        let mut exits = Vec::new();
        match self.meets_window(curve.carrier(), (t0, t1), [from, to], 0, &mut exits) {
            Some(()) => Meeting::at(exits),
            None => Meeting::NotRead,
        }
    }

    /// **A circle's or an ellipse's arc, wherever it stands**, in closed form.
    /// Past `φ` of its parameter from its first end, which is `m` to the side
    /// of the ray, its own side is
    ///
    /// `m + a·sin φ + b·(1 − cos φ) = (a·sin φ − b·cos φ) − k`,
    ///
    /// `a` and `b` being `v`'s and `c`'s sides and `k = −(m + b)` its centre's
    /// the other way. So over a turn it crosses the ray's line twice at the
    /// most, at `(sin φ, cos φ) = (a·k ± b·w, −b·k ± a·w)/(a² + b²)` with
    /// `w² = a² + b² − k²`, and there its side changes at the rate `±w`: **the
    /// one crossing is to the left alone and the other to the right alone**.
    /// An arc with its ends on two sides makes the one that changes sides so.
    /// One with both on one side makes both or neither, as it holds the point
    /// of the turn farthest to the other side or not. The ends' sides are
    /// their vertices', which the edges beside it start from: a ray through a
    /// vertex is not passed over by both.
    ///
    /// Where the arc leaves the ray's start, `m` is nothing, that end is on
    /// the side the arc leaves by, and the crossing there is not one. One that
    /// comes back to the ray is not read unless the face is a plane or its far
    /// side is told from its near (`one_sheet`): it is seen folded over itself.
    fn meets_conic(&self, arc: &Arc<T>, one_sheet: bool) -> Meeting<T> {
        let zero = T::zero();
        let one = T::one();
        let &Arc { v, c, span, ends } = arc;
        let leaves = ends[0].at_start;
        let (m, along) = if leaves {
            (zero, zero)
        } else {
            self.sees(ends[0].point)
        };
        let [a, b] = [v, c].map(|x| x.dot(self.across));
        let [e, f] = [v, c].map(|x| x.dot(self.d));
        let last = if ends[1].at_start {
            zero
        } else {
            self.sees(ends[1].point).0
        };
        let left_of = |x: T| {
            if structure_ascends(zero, x) {
                Some(true)
            } else if structure_ascends(x, zero) {
                Some(false)
            } else {
                None
            }
        };
        let from = left_of(if leaves { a } else { m });
        // A whole turn comes back to the ray's start from the other side.
        let to = if leaves && ends[1].at_start {
            from.map(|left| !left)
        } else {
            left_of(last)
        };
        if leaves && from.is_none() {
            return Meeting::NotRead;
        }
        // Whether the arc holds the point at `(sin φ, cos φ)`, times what
        // scales the two.
        let (half_sin, half_cos) = (span / T::from_f64(2.0)).sin_cos();
        let holds =
            |sin: T, cos: T, of: T| left_of(cos * half_cos + sin * half_sin - of * half_cos);
        let size = a.powi(2) + b.powi(2);
        if left_of(size) != Some(true) {
            return Meeting::NotRead;
        }
        let k = -(m + b);
        let square = if leaves {
            a.powi(2)
        } else {
            a.powi(2) - m * (m + b + b)
        };
        // Its curve stands clear of the ray's line. Its vertices, each as far
        // off the curve as the tolerance, can still be on two sides of it, and
        // then it is met where it comes nearest.
        let clear = structure_ascends(square, zero);
        if clear && from.is_some() && from == to {
            return Meeting::NotMet;
        }
        let w = square.max(zero).sqrt();
        let crossing = |to_left: bool| {
            let w = if to_left { w } else { -w };
            let (sin, cos) = ((a * k + b * w) / size, (a * w - b * k) / size);
            (sin, cos, along + e * sin + f * (one - cos))
        };
        let mut exits = Vec::new();
        // The crossing that leaves the arc on its far end's side, and the
        // other, which is at the ray's start where the arc leaves it.
        for to_left in [true, false] {
            if leaves && from == Some(to_left) {
                continue;
            }
            let (sin, cos, t) = crossing(to_left);
            let every = match (from, to) {
                (Some(x), Some(y)) if x != y => {
                    if y != to_left {
                        continue;
                    }
                    true
                }
                (Some(_), Some(_)) if leaves => continue,
                (Some(x), Some(_)) => {
                    let (sin, cos) = if x { (-a, b) } else { (a, -b) };
                    match holds(sin, cos, size.sqrt()) {
                        Some(false) => continue,
                        held => held == Some(true) && structure_ascends(zero, w),
                    }
                }
                _ => {
                    if clear || holds(sin, cos, one) == Some(false) {
                        continue;
                    }
                    false
                }
            };
            exits.push(Exit {
                along: (t, t),
                met: every,
                at: Some(ends[0].point + v * sin + c * (one - cos)),
            });
        }
        // An end that the ray may pass through is met there, whichever side
        // rounding puts the crossing beside it on.
        for (end, left) in ends.into_iter().zip([from, to]) {
            if left.is_none() && !end.at_start {
                let t = self.sees(end.point).1;
                exits.push(Exit {
                    along: (t, t),
                    met: false,
                    at: Some(end.point),
                });
            }
        }
        if leaves && !one_sheet && !exits.is_empty() {
            return Meeting::NotRead;
        }
        Meeting::at(exits)
    }

    /// A curve over `window`, between `ends`, which the windows on either side
    /// of it share: by its cover, halved while it is astride the ray and not
    /// close ([`HALVED`]). A window that leaves the ray's start is not met where
    /// every point of its nets but that one is on one side, which a spline alone
    /// tells ([`Curve3::spline_nets`]). `None` where a window is not read.
    fn meets_window(
        &self,
        curve: &Curve3<T>,
        window: (T, T),
        ends: [End<T>; 2],
        halved: u32,
        exits: &mut Vec<Exit<T>>,
    ) -> Option<()> {
        let zero = T::zero();
        let hull = |seen: Option<((T, T), (T, T))>, (s, t): (T, T)| {
            Some(seen.map_or(((s, s), (t, t)), |(across, along)| {
                (
                    (across.0.min(s), across.1.max(s)),
                    (along.0.min(t), along.1.max(t)),
                )
            }))
        };
        let [starts, stops] = ends.map(|end| end.at_start);
        let of = ParamWindow::new(window.0, window.1);
        let within = if starts || stops {
            let nets = curve.spline_nets(of)?;
            let last = nets.len() - 1;
            let points = nets.iter().enumerate().flat_map(|(i, net)| {
                let skip = usize::from(starts && i == 0);
                let take = net.len() - usize::from(stops && i == last);
                net.get(skip..take).unwrap_or_default().iter().copied()
            });
            points.map(|q| self.sees(q)).fold(None, hull)?
        } else {
            // cover-reader: two-sided — a curved edge of a face, as a ray in its tangent plane can meet it: a looser cover meets a ray the edge misses, or meets it nearer, and bounds the face's run (`face_run`) from below by less; the bound from above is the farthest meeting any edge can have, so the run lies between the two whatever the cover adds
            let cover = crate::cover::arc_cover(curve, window).ok()?;
            (
                cover.range_along(self.p, self.across),
                cover.range_along(self.p, self.d),
            )
        };
        let (across, along) = ends
            .into_iter()
            .filter(|end| !end.at_start)
            .map(|end| self.sees(end.point))
            .fold(Some(within), hull)?;
        if structure_ascends(zero, across.0) || structure_ascends(across.1, zero) {
            return Some(());
        }
        let leaves = starts || stops;
        if !leaves && structure_ascends(along.1, zero) {
            return Some(());
        }
        let ahead = !leaves && structure_ascends(zero, along.0);
        let close = ahead && structure_ascends(along.1, T::from_f64(2.0) * along.0);
        let ends_at = window.0.point_value().zip(window.1.point_value());
        let Some((lo, hi)) = ends_at.filter(|_| !close && halved < HALVED) else {
            return ahead.then(|| {
                exits.push(Exit {
                    along,
                    met: false,
                    at: None,
                })
            });
        };
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: where a window is cut, which the reading chooses
        let mid = T::from_f64(geom_core::bracket_mid((lo, hi)));
        let cut = End {
            point: curve.eval(mid),
            at_start: false,
        };
        self.meets_window(curve, (window.0, mid), [ends[0], cut], halved + 1, exits)?;
        self.meets_window(curve, (mid, window.1), [cut, ends[1]], halved + 1, exits)
    }
}

/// A circle's or an ellipse's arc from its first end: its velocity there, its
/// second derivative, which is the way to its centre, and how much of its
/// parameter it runs, a turn at most.
struct Arc<T: Real> {
    v: Vec3<T>,
    c: Vec3<T>,
    span: T,
    ends: [End<T>; 2],
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::star::Star;
    use crate::test_support_fixtures::{Prism, prism_z};
    use geom_brep::LeverBounds;
    use geom_core::test_support::{RawEnds as _, fixture};
    use geom_core::{Interval, Tol};

    /// A square of side 2 with a notch down from its top edge: 0.5 wide,
    /// from (0.5, 2) down to (0.5, 1), with a corner at (1.25, 0) in its bottom
    /// edge where nothing turns.
    const NOTCHED: [(f64, f64); 9] = [
        (0.0, 0.0),
        (1.25, 0.0),
        (2.0, 0.0),
        (2.0, 2.0),
        (1.0, 2.0),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.5, 2.0),
        (0.0, 2.0),
    ];

    /// The ray from the origin along the angle `turn` in the plane `z = 0`.
    fn ray<T: Decide>(turn: T) -> Ray<T> {
        let (s, c) = turn.sin_cos();
        Ray {
            p: Point3::new(T::zero(), T::zero(), T::zero()),
            across: Vec3::new(-s, c, T::zero()),
            d: Vec3::new(c, s, T::zero()),
        }
    }

    /// The point at `φ` of the ellipse of semi-axes 2 and 1 about `centre`,
    /// turned by `lean`, with its two derivatives.
    fn on_ellipse(centre: (f64, f64), lean: f64, phi: f64) -> [Vec3<f64>; 3] {
        let (x, y) = (
            Vec3::new(lean.cos(), lean.sin(), 0.0) * 2.0,
            Vec3::new(-lean.sin(), lean.cos(), 0.0),
        );
        let (s, c) = phi.sin_cos();
        let off = x * c + y * s;
        [
            Vec3::new(centre.0, centre.1, 0.0) + off,
            y * c - x * s,
            -off,
        ]
    }

    /// The arc of [`on_ellipse`] from `phi` over `span`, `at_start` saying
    /// which of its ends is the origin.
    fn arc<T: Decide>(
        (centre, lean, phi, span): ((f64, f64), f64, f64, f64),
        at_start: [bool; 2],
    ) -> Arc<T> {
        let up = |v: Vec3<f64>| Vec3::new(fixture::<T>(v.x), fixture(v.y), fixture(v.z));
        let [first, v, c] = on_ellipse(centre, lean, phi);
        let [last, ..] = on_ellipse(centre, lean, phi + span);
        let origin = Point3::new(T::zero(), T::zero(), T::zero());
        Arc {
            v: up(v),
            c: up(c),
            span: fixture(span),
            ends: [(first, at_start[0]), (last, at_start[1])].map(|(at, at_start)| End {
                point: origin + up(at),
                at_start,
            }),
        }
    }

    /// Where `at`, over `[0, 1]`, crosses the ray's line, by stepping along it.
    fn stepped(ray: &Ray<f64>, at: impl Fn(f64) -> Point3<f64>) -> Vec<f64> {
        const STEPS: u32 = 4000;
        let seen: Vec<_> = (0..=STEPS)
            .map(|k| ray.sees(at(f64::from(k) / f64::from(STEPS))))
            .collect();
        let crossed = seen.windows(2).filter(|w| (w[0].0 > 0.0) != (w[1].0 > 0.0));
        let mut along: Vec<_> = crossed
            .map(|w| w[0].1 - w[0].0 * (w[1].1 - w[0].1) / (w[1].0 - w[0].0))
            .collect();
        along.sort_by(f64::total_cmp);
        along
    }

    fn exits<T: Real>(met: Meeting<T>) -> Option<Vec<Exit<T>>> {
        match met {
            Meeting::NotRead => None,
            Meeting::NotMet => Some(Vec::new()),
            Meeting::Ends { along, .. } => panic!("no arc ends on the ray: {along:?}"),
            Meeting::At(exits) => Some(exits),
        }
    }

    /// A draw of `[0, 1)`.
    fn draws() -> impl FnMut() -> f64 {
        let mut state = 0x1234_5678_9abc_u64;
        move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 31)
        }
    }

    /// **An ellipse's arc is met where it crosses the ray's line and nowhere
    /// else**, wherever it stands to the ray's start: beside it, round it and
    /// behind it, short and over most of a turn, against the arc stepped along.
    /// Red where an arc with both ends on one side is taken to miss, where the
    /// crossing of the other direction is taken, or with either root's sign.
    #[test]
    fn an_arc_is_met_where_it_crosses_the_ray_wherever_it_stands() {
        arcs_are_met_where_they_cross(2000);
    }

    fn arcs_are_met_where_they_cross(drawn: u32) {
        let mut draw = draws();
        let (mut both, mut one, mut none) = (0, 0, 0);
        for k in 0..drawn {
            let centre = (4.0 * draw() - 2.0, 4.0 * draw() - 2.0);
            let (lean, phi, span) = (3.0 * draw(), 6.0 * draw(), 6.2 * draw() + 0.05);
            let ray = ray(6.3 * draw());
            let want = stepped(&ray, |t| {
                Point3::origin() + on_ellipse(centre, lean, phi + t * span)[0]
            });
            let met = ray.meets_conic(&arc((centre, lean, phi, span), [false; 2]), true);
            let mut got = exits(met).expect("a flat arc is read");
            got.sort_by(|a, b| a.along.0.total_cmp(&b.along.0));
            assert_eq!(got.len(), want.len(), "{k}: {got:?}, stepped {want:?}");
            for (exit, want) in got.iter().zip(&want) {
                assert!(exit.met, "{k}: at one value it is met or not");
                assert!((exit.along.0 - want).abs() < 1e-4, "{k}: {got:?}, {want:?}");
            }
            *[&mut none, &mut one, &mut both][want.len()] += 1;
        }
        let some = drawn / 10;
        assert!(
            none > some && one > some && both > some,
            "{none} {one} {both}"
        );
    }

    /// **The three draws below and above, a few of each**: no crossing of an arc
    /// or a spline is passed over, beside the ray's start, round it and leaving
    /// it. Red where either root of a conic, or a window of a spline, is.
    #[test]
    fn a_few_drawn_curves_are_met_where_they_cross_the_ray() {
        arcs_are_met_where_they_cross(80);
        leaving_arcs_are_met_where_they_come_back(30);
        splines_are_met_where_they_cross(10);
    }

    /// **An arc that leaves the ray's start is met where it comes back**, from
    /// either of its ends and round to its start again, and not at the start.
    /// On a face that may be seen folded one that comes back is not read.
    /// Red where the crossing at the start is kept, or the arc is taken to turn
    /// however short it is.
    #[test]
    fn an_arc_that_leaves_the_vertex_is_met_where_it_comes_back() {
        leaving_arcs_are_met_where_they_come_back(1000);
    }

    fn leaving_arcs_are_met_where_they_come_back(drawn: u32) {
        use core::f64::consts::TAU;
        let mut draw = draws();
        let mut back = 0;
        for k in 0..drawn {
            let (lean, phi) = (3.0 * draw(), 6.0 * draw());
            let whole = k % 5 == 0;
            let span = if whole { TAU } else { 6.0 * draw() + 0.1 };
            // The first end stands at the origin.
            let [off, ..] = on_ellipse((0.0, 0.0), lean, phi);
            let centre = (-off.x, -off.y);
            let ray = ray(6.3 * draw());
            let want: Vec<_> = stepped(&ray, |t| {
                let t = 1e-3 + t * (1.0 - 2e-3 * f64::from(whole));
                Point3::origin() + on_ellipse(centre, lean, phi + t.min(1.0) * span)[0]
            });
            let leaving = arc::<f64>((centre, lean, phi, span), [true, whole]);
            let got = exits(ray.meets_conic(&leaving, true)).expect("off the arc's tangent");
            let got: Vec<_> = got.iter().map(|exit| exit.along.0).collect();
            assert_eq!(got.len(), want.len(), "{k}: {got:?}, stepped {want:?}");
            if let ([got], [want]) = (&got[..], &want[..]) {
                assert!((got - want).abs() < 1e-3, "{k}: {got}, stepped {want}");
                back += 1;
            }
            let folded = ray.meets_conic(&leaving, false);
            let folded = matches!(folded, Meeting::NotRead);
            assert_eq!(folded, !want.is_empty(), "{k}");
        }
        assert!(back > drawn / 5, "{back}");
    }

    /// **Over a box of directions an arc's crossings enclose each one's**,
    /// across an end of the arc and across a tangent to it, where the number
    /// of them changes; and it is met by all of them only where it is.
    #[test]
    fn a_boxed_direction_meets_an_arc_where_each_of_its_values_does() {
        let mut draw = draws();
        let (mut certain, mut some) = (0, 0);
        for k in 0..600 {
            let centre = (4.0 * draw() - 2.0, 4.0 * draw() - 2.0);
            let shape = (centre, 3.0 * draw(), 6.0 * draw(), 6.0 * draw() + 0.1);
            let (mid, half) = (6.3 * draw(), 0.05 * draw());
            let boxed = ray(Interval::from_bounds(mid - half, mid + half))
                .meets_conic(&arc(shape, [false; 2]), true);
            let boxed = exits(boxed).expect("a flat arc is read");
            for i in 0..=10 {
                let turn = mid + half * (f64::from(i) / 5.0 - 1.0);
                let own = exits(ray(turn).meets_conic(&arc(shape, [false; 2]), true))
                    .expect("a flat arc is read");
                let holds = |t: f64| {
                    let within = |exit: &&Exit<Interval>| {
                        exit.along.0.lo() <= t + 1e-9 && t <= exit.along.1.hi() + 1e-9
                    };
                    boxed.iter().any(|exit| within(&exit))
                };
                assert!(
                    own.iter().all(|exit| holds(exit.along.0)),
                    "{k}: {own:?} in {boxed:?}"
                );
                let every = boxed.iter().filter(|exit| exit.met).count();
                assert!(own.len() >= every, "{k}: {own:?}, all of {boxed:?}");
            }
            certain += usize::from(boxed.iter().any(|exit| exit.met));
            some += usize::from(boxed.iter().any(|exit| !exit.met));
        }
        assert!(certain > 100 && some > 10, "{certain} {some}");
    }

    /// **A ray that ends on the vertex between two arcs leaves by it**, askew
    /// ellipses from end to end of a long axis, whichever of the two its
    /// rounding puts the ray on. Red where each arc says for itself whether it
    /// runs so far: both can round to not.
    #[test]
    fn a_ray_through_the_vertex_between_two_arcs_is_met() {
        use core::f64::consts::PI;
        for k in 0..200 {
            let turn = 0.01 + 0.03 * f64::from(k);
            let ray = ray(turn);
            let far = End {
                point: Point3::origin() + ray.d * 4.0,
                at_start: false,
            };
            for leaves in [true, false] {
                // From the origin, or from a quarter turn round either way.
                let met = [1.0, -1.0].map(|way| {
                    let [first, v, c] = if leaves {
                        [Vec3::zero(), ray.across * way, ray.d * 2.0]
                    } else {
                        [
                            ray.d * 2.0 + ray.across * way,
                            ray.d * 2.0,
                            ray.across * -way,
                        ]
                    };
                    let first = End {
                        point: Point3::origin() + first,
                        at_start: leaves,
                    };
                    let span = if leaves { PI } else { 0.5 * PI };
                    let ends = [first, far];
                    exits(ray.meets_conic(&Arc { v, c, span, ends }, true)).expect("read")
                });
                let least = met.iter().flatten().map(|exit| exit.along.0);
                let least = least.reduce(f64::min).expect("an arc meets it");
                assert!((least - 4.0).abs() < 1e-12, "{k} {leaves}: {met:?}");
            }
        }
    }

    /// **A spline is met where it crosses the ray, and no nearer than its
    /// windows**: beside the ray's start, round it, leaving it, bent back over
    /// the ray at once, and closed with its seam there. Red where a window that
    /// reaches the start is not halved, or the start itself counts as met.
    #[test]
    fn a_spline_is_met_where_it_crosses_the_ray_wherever_it_stands() {
        splines_are_met_where_they_cross(180);
    }

    fn splines_are_met_where_they_cross(turns: u32) {
        let spline = |points: &[(f64, f64)]| {
            let points: Vec<_> = points
                .iter()
                .map(|&(x, y)| Point3::new(x, y, 0.0))
                .collect();
            let n = points.len();
            // Cubic, clamped, its inner knots even.
            let inner = (1..=n - 4).map(|k| k as f64 / (n - 3) as f64);
            let knots = core::iter::repeat_n(0.0, 4)
                .chain(inner)
                .chain(core::iter::repeat_n(1.0, 4));
            let weights = vec![1.0; n];
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::KnotVector::clamped(knots.collect(), 3).unwrap(),
                    points,
                    weights,
                )
                .unwrap(),
            ))
        };
        let round = [
            (1.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.2),
            (-1.4, 0.0),
            (-0.9, -1.1),
            (0.8, -1.3),
            (1.1, -0.4),
        ];
        let seam = [
            (0.0, 0.0),
            (0.5, 0.1),
            (1.5, 0.6),
            (1.0, 1.6),
            (0.0, 1.8),
            (-0.6, 0.7),
            (0.0, 0.0),
        ];
        let bent = [(0.0, 0.0), (0.1, 0.4), (1.5, -0.4), (2.0, 1.0), (0.5, 2.0)];
        for (name, points, at_start) in [
            ("round", &round[..], [false; 2]),
            ("seam", &seam[..], [true, true]),
            ("bent", &bent[..], [true, false]),
        ] {
            let curve = spline(points);
            let ends = [0.0, 1.0].map(|t| curve.eval(t));
            let ends = [0, 1].map(|i| End {
                point: ends[i],
                at_start: at_start[i],
            });
            let (mut read, mut met) = (0, 0);
            for k in 0..turns {
                let ray = ray(0.0123 + 6.282 * f64::from(k) / f64::from(turns));
                let want = stepped(&ray, |t| {
                    let (lo, hi) = (
                        1e-6 * f64::from(at_start[0]),
                        1.0 - 1e-6 * f64::from(at_start[1]),
                    );
                    curve.eval(lo + t * (hi - lo))
                });
                let mut got = Vec::new();
                if ray
                    .meets_window(&curve, (0.0, 1.0), ends, 0, &mut got)
                    .is_none()
                {
                    continue;
                }
                read += 1;
                met += u32::from(!want.is_empty());
                let holds = |t: f64| {
                    got.iter()
                        .any(|exit| exit.along.0 <= t + 1e-6 && t <= exit.along.1 + 1e-6)
                };
                assert!(
                    want.iter().all(|&t| t < 0.0 || holds(t)),
                    "{name} {k}: {got:?} {want:?}"
                );
                let ahead = want.iter().copied().filter(|&t| t > 0.0).reduce(f64::min);
                let least = got.iter().map(|exit| exit.along.0).reduce(f64::min);
                if let (Some(want), Some(got)) = (ahead, least) {
                    assert!(got >= 0.5 * want - 1e-6, "{name} {k}: {got} for {want}");
                }
            }
            assert!(
                20 * read > 18 * turns && 3 * met > turns,
                "{name}: {read} read, {met} met"
            );
        }
    }

    fn notched<T: Decide + crate::props::AtRestPolicy>() -> Prism<T> {
        prism_z(&NOTCHED, 0.0, 1.0, Tol::witness())
    }

    /// **An arc whose ends stand on two sides of the ray is met, though its
    /// curve clears the ray's line**: a circle of radius 1e-3 that comes within
    /// 0.1 ε of the line and ends beside it there, its vertices 0.9 ε off the
    /// curve. Red where the curve's own distance is asked before its ends'
    /// sides: the edge after it starts past the ray, and neither is met.
    #[test]
    fn an_arc_that_grazes_the_ray_is_met_by_its_ends_sides() {
        let (radius, eps) = (1e-3, 1e-9);
        let centre = Vec3::new(1.0, radius + 0.1 * eps, 0.0);
        let on = |at: f64| Vec3::new(at.cos(), at.sin(), 0.0) * radius;
        let down = -0.5 * core::f64::consts::PI;
        for past in [-5e-4, 0.0, 5e-4] {
            let span = 0.5 * core::f64::consts::PI + past;
            let first = on(down - span);
            let up = Vec3::new(0.0, 1.0, 0.0) * (0.9 * eps);
            let ends = [centre + first + up, centre + on(down) - up];
            let arc = Arc {
                v: Vec3::new(-first.y, first.x, 0.0),
                c: -first,
                span,
                ends: ends.map(|at| End {
                    point: Point3::origin() + at,
                    at_start: false,
                }),
            };
            let got = exits(ray(0.0).meets_conic(&arc, true)).expect("a flat arc is read");
            let [exit] = got[..] else {
                panic!("one crossing: {got:?}");
            };
            assert!(exit.met && (exit.along.0 - 1.0).abs() < 1e-5, "{exit:?}");
        }
    }

    /// A conic of semi-axes `radii` in a plane `tip` off the ray's, turned by
    /// `lean`: its point at `phi` and the two derivatives, at any scalar.
    fn conic_at<T: Decide>(
        (cx, cy): (T, T),
        (ru, rv): (f64, f64),
        (lean, tip): (T, T),
        phi: T,
    ) -> [Vec3<T>; 3] {
        let (sl, cl) = lean.sin_cos();
        let (st, ct) = tip.sin_cos();
        let (ru, rv) = (fixture::<T>(ru), fixture::<T>(rv));
        let x = Vec3::new(cl, sl, T::zero()) * ru;
        let y = Vec3::new(-sl * ct, cl * ct, st) * rv;
        let (s, c) = phi.sin_cos();
        let off = x * c + y * s;
        [Vec3::new(cx, cy, T::zero()) + off, y * c - x * s, -off]
    }

    /// **No crossing of a drawn conic is passed over**, whatever its radii
    /// against its distance, near edge-on to the ray's plane, or with its ends'
    /// vertices up to ε off it: a crossing decided past that on both sides is
    /// within an exit. Over a box of every number that places
    /// the arc and the ray, each member's own exits lie within the box's, and
    /// it is met by all only where each meets it.
    #[test]
    fn no_crossing_of_a_drawn_conic_is_passed_over() {
        let mut draw = draws();
        let (mut seen, mut boxes, mut sure) = (0, 0, 0);
        let (mut unread, mut lost, mut outside, mut false_met) = (0, vec![], vec![], vec![]);
        for k in 0..6000 {
            let mut pick = |of: &[f64]| of[(draw() * of.len() as f64) as usize];
            let radii = (pick(&[1e-4, 0.1, 1.0, 30.0, 1e4]), pick(&[0.05, 0.5, 1.0]));
            let radii = (radii.0, radii.0 * radii.1);
            let edge_on = core::f64::consts::FRAC_PI_2;
            let tip = pick(&[0.0, 0.7, 1.3, 1.5, edge_on - 1e-4, edge_on - 1e-10]);
            let half = pick(&[1e-9, 1e-6, 1e-3, 3e-2]);
            let off = pick(&[0.0, 1e-10, 9e-10]);
            let size = radii.0;
            // About the centre, near the rim, or far off.
            let far = size * pick(&[0.2, 0.9, 1.0, 1.1, 3.0]);
            let leaves = pick(&[0.0, 0.0, 1.0]) > 0.5;
            let at = 6.3 * draw();
            let centre = (far * at.cos(), far * at.sin());
            let (lean, phi, span) = (3.0 * draw(), 6.3 * draw(), 6.2 * draw() + 0.05);
            let whole = draw() < 0.2;
            let span = if whole { core::f64::consts::TAU } else { span };
            let turn = 6.3 * draw();
            // An arc that leaves the ray's start has its first end there.
            let centre = if leaves {
                let [o, ..] = conic_at((0.0, 0.0), radii, (lean, tip), phi);
                (-o.x, -o.y)
            } else {
                centre
            };
            let wob = [draw(), draw(), draw()].map(|x| (2.0 * x - 1.0) * off);
            let read = |by: [f64; 5]| {
                let c = (centre.0 + by[0] * size, centre.1 + by[1] * size);
                let of = |t: f64| conic_at(c, radii, (lean + by[2], tip), phi + t * span)[0];
                let r = ray(turn + by[3]);
                let [first, v, cc] = conic_at(c, radii, (lean + by[2], tip), phi);
                let o = Point3::origin();
                let w = Vec3::new(wob[0], wob[1], wob[2]);
                let last = if whole { first } else { of(1.0) };
                let ends = [
                    End {
                        point: if leaves { o } else { o + first + w },
                        at_start: leaves,
                    },
                    End {
                        point: if leaves && whole {
                            o
                        } else {
                            o + last + w * if whole { 1.0 } else { -1.0 }
                        },
                        at_start: leaves && whole,
                    },
                ];
                (
                    r,
                    r.meets_conic(
                        &Arc {
                            v,
                            c: cc,
                            span,
                            ends,
                        },
                        true,
                    ),
                    c,
                    by,
                )
            };
            let (r, met, ..) = read([0.0; 5]);
            let Some(got) = exits(met) else {
                unread += 1;
                continue;
            };
            let of =
                |t: f64| Point3::origin() + conic_at(centre, radii, (lean, tip), phi + t * span)[0];
            // Crossings by stepping, both sides past ε, but the start's own.
            let n = 3000;
            let pts: Vec<_> = (0..=n)
                .map(|i| r.sees(of(f64::from(i) / f64::from(n))))
                .collect();
            let mut last: Option<(f64, f64, usize)> = None;
            for (i, &(s, t)) in pts.iter().enumerate() {
                if s.abs() < 3e-9 {
                    continue;
                }
                if let Some((s0, _, i0)) = last
                    && (s0 > 0.0) != (s > 0.0)
                {
                    let lo = pts[i0..=i]
                        .iter()
                        .map(|p| p.1)
                        .fold(f64::INFINITY, f64::min);
                    let hi = pts[i0..=i]
                        .iter()
                        .map(|p| p.1)
                        .fold(f64::NEG_INFINITY, f64::max);
                    let slack = 1e-6 * (1.0 + size);
                    seen += 1;
                    let start = leaves
                        && lo.abs().min(hi.abs()) < 1e-2 * size
                        && (i0 < 3 || i > n as usize - 3);
                    if !start
                        && !got
                            .iter()
                            .any(|e| e.along.0 <= hi + slack && lo - slack <= e.along.1)
                    {
                        lost.push(format!("{k}: r {radii:?} tip {tip} leaves {leaves} whole {whole} off {off} step {lo} {hi} got {got:?}"));
                    }
                }
                last = Some((s, t, i));
            }
            if off != 0.0 {
                continue;
            }
            // Over a box of all of them.
            let iv = |mid: f64, h: f64| Interval::from_bounds(mid - h, mid + h);
            let h = half;
            let c = (iv(centre.0, h * size), iv(centre.1, h * size));
            let (il, it) = (iv(lean, h), Interval::from_bounds(turn - h, turn + h));
            let [first, v, cc] = conic_at(c, radii, (il, fixture(tip)), fixture(phi));
            let [end, ..] = conic_at(c, radii, (il, fixture(tip)), fixture(phi + span));
            let o = Point3::new(fixture::<Interval>(0.0), fixture(0.0), fixture(0.0));
            if leaves {
                continue;
            }
            let end = if whole { first } else { end };
            let ends = [first, end].map(|p| End {
                point: o + p,
                at_start: false,
            });
            let boxed = ray(it).meets_conic(
                &Arc {
                    v,
                    c: cc,
                    span: fixture(span),
                    ends,
                },
                true,
            );
            let Some(boxed) = exits(boxed) else { continue };
            boxes += 1;
            sure += usize::from(boxed.iter().any(|e| e.met));
            for _ in 0..12 {
                let mut d = || (2.0 * draw() - 1.0) * h;
                let by = [d(), d(), d(), d(), 0.0];
                let Some(own) = exits(read(by).1) else {
                    continue;
                };
                let slack = 1e-9 * (1.0 + size);
                for e in &own {
                    if !boxed.iter().any(|b| {
                        b.along.0.lo() <= e.along.0 + slack && e.along.1 <= b.along.1.hi() + slack
                    }) {
                        outside.push(format!(
                            "{k}: r {radii:?} tip {tip} h {h} own {own:?} box {boxed:?}"
                        ));
                    }
                }
                if own.len() < boxed.iter().filter(|b| b.met).count() {
                    false_met.push(format!(
                        "{k}: r {radii:?} tip {tip} h {h} own {own:?} box {boxed:?}"
                    ));
                }
            }
        }
        assert!(seen > 3000 && boxes > 1000 && sure > 400 && unread == 0);
        assert!(lost.is_empty(), "passed over: {lost:#?}");
        assert!(outside.is_empty(), "outside its box: {outside:#?}");
        assert!(false_met.is_empty(), "not met by all: {false_met:#?}");
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The run of the notched prism's cap from corner `k` along `(x, y)`.
    fn from_corner<T: Decide + crate::props::AtRestPolicy>(
        p: &Prism<T>,
        k: usize,
        (x, y): (T, T),
    ) -> Option<LeverBounds<T>> {
        let d = Vec3::new(x, y, T::zero()).normalize();
        let z = Vec3::new(T::zero(), T::zero(), T::one());
        face_run(&p.body, (p.top_face, z), (p.top[k], &[]), d, band())
    }

    /// **Past an edge that ends on the ray the face can go on**: a cap whose edge
    /// runs 0.42 along the ray and turns off away from it, and whose far side stands
    /// square across the ray 1 out. Red where that end is taken for the exit: the run
    /// is then 0.42 exactly.
    #[test]
    fn a_face_goes_on_past_an_edge_that_ends_on_the_ray() {
        // A hair off the ray, so that the edge after it is wholly to one side.
        let off = -0.5 * band().zero();
        let past = [
            (0.0, 0.0),
            (0.42, off),
            (0.42, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        let p: Prism<f64> = prism_z(&past, 0.0, 1.0, Tol::witness());
        let run = from_corner(&p, 0, (1.0, 0.0)).expect("a far side across it");
        let (least, most) = (run.below().length(), run.above().length());
        assert!(
            (least - 0.42).abs() < 1e-12 && (most - 1.0).abs() < 1e-12,
            "{run:?}"
        );
    }

    /// **An edge met within the band of the vertex gives no run**: a cap whose
    /// middle is five ε deep, seen from the middle of its foot. Red where any
    /// meeting ahead is taken for the run: five ε then says how far the face goes.
    #[test]
    fn an_edge_within_the_band_of_the_vertex_gives_no_run() {
        let off = 5.0 * band().zero();
        let thin = [
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (1.5, 2.0),
            (1.5, off),
            (0.5, off),
            (0.5, 2.0),
            (0.0, 2.0),
        ];
        let p: Prism<f64> = prism_z(&thin, 0.0, 1.0, Tol::witness());
        assert!(from_corner(&p, 1, (0.0, 1.0)).is_none());
        let along = from_corner(&p, 0, (0.2, 1.0)).expect("a run beside it");
        assert!((along.below().length() - 2.0 * 1.04_f64.sqrt()).abs() < 1e-9);
    }

    /// **A face runs to the first edge it meets**, past none: into the notch
    /// and not to the far side beyond it; from a straight corner, whose own
    /// two edges it leaves; and out through a corner. Red where the farthest
    /// edge is taken, or an edge at the vertex itself.
    #[test]
    fn a_face_runs_to_its_first_edge() {
        let p = notched::<f64>();
        for (k, d, want) in [
            (0, (0.75, 1.0), 1.25),
            (0, (1.0, 0.25), 2.0 * 1.0625_f64.sqrt()),
            (1, (-0.5, 1.0), 1.25_f64.sqrt()),
            (1, (-1.0, 1.0), 1.25 * 2.0_f64.sqrt()),
            (1, (1.0, 1.0), 0.75 * 2.0_f64.sqrt()),
            (0, (0.25, 2.0), 2.0 * 1.015_625_f64.sqrt()),
            (0, (1.0, 1.0), 2.0_f64.sqrt()),
        ] {
            let run = from_corner(&p, k, d).expect("a planar face of lines");
            assert!(
                (run.below().length() - want).abs() < 1e-12,
                "corner {k} along {d:?}: {run:?}, not {want}"
            );
        }
    }

    /// **A run over a box of directions encloses each one's**, across a corner
    /// of the boundary, where the edge met changes: the notch's bottom from
    /// 0.75 to 1.25 over a height of 1, and the far side past it. Red where an
    /// edge that some directions miss is passed over, or bounds the run from
    /// above.
    #[test]
    fn a_boxed_direction_runs_as_far_as_each_of_its_values() {
        let (p, over) = (notched::<f64>(), notched::<Interval>());
        for (lo, hi) in [(0.6, 0.9), (0.9, 1.1), (0.45, 0.55), (0.3, 1.4)] {
            let boxed = from_corner(&over, 0, (Interval::from_bounds(lo, hi), fixture(1.0)))
                .expect("a planar face of lines");
            let (least, most) = (boxed.below().length().lo(), boxed.above().length().hi());
            for i in 0..=20 {
                let x = lo + (hi - lo) * f64::from(i) / 20.0;
                let own = from_corner(&p, 0, (x, 1.0)).expect("a planar face of lines");
                assert!(
                    least <= own.below().length() && own.below().length() <= most,
                    "{x} in [{lo}, {hi}]: {own:?} in [{least}, {most}]"
                );
            }
        }
    }

    /// **A corner's divider runs as far as its face**, whatever its edges
    /// reach: the notched prism's cap at its straight corner to the far edge,
    /// 2 away, where the shorter edge reaches 0.75, and at the notch's corner
    /// to the square's, where it reaches 0.5. A half disc's cap runs from its
    /// arc's start along the chord to the arc. A cylinder wall runs from its
    /// corner to its far ruling, as its tangent plane sees it, and not back to
    /// the rim that leaves the corner, seen edge-on.
    #[test]
    fn a_corners_divider_runs_as_far_as_its_face() {
        let p = notched::<f64>();
        let tips = crate::sector_shape::SlitTips::of(&p.body);
        let runs = |k: usize| {
            let star = Star::walk(&p.body, p.top[k], &tips, band()).unwrap();
            let cap = Vec3::new(0.0, 0.0, 1.0);
            star.bounds
                .iter()
                .filter(|b| !b.real() && b.dir.get().dot(cap).abs() < 1e-9)
                .map(|b| match b.support() {
                    crate::bound_side::BoundSupport::Bisector { reach, run, .. } => (
                        reach.over().unwrap().below().length(),
                        run.map(|run| run.below().length()),
                    ),
                    other => panic!("a divider: {other:?}"),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(runs(1), vec![(0.75, Some(2.0))]);
        let [(reach, Some(run))] = runs(5)[..] else {
            panic!("one divider, and its run");
        };
        assert!(
            reach == 0.5 && (run - 2.0_f64.sqrt()).abs() < 1e-12,
            "{run}"
        );
        let (body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, Tol::witness());
        let start = |body: &Body<f64>| {
            body.vertex_points()
                .find(|(_, p)| (*p - Point3::new(1.0, 0.0, 0.0)).norm() < 1e-9)
                .expect("a vertex at (1, 0, 0)")
                .0
        };
        let up = Vec3::new(0.0, 0.0, 1.0);
        let into = Vec3::new(-1.0, 1.0, 0.0).normalize();
        let run = face_run(&body, (cap, up), (start(&body), &[]), into, band())
            .expect("a circle's chord");
        assert!(
            (run.below().length() - 2.0_f64.sqrt()).abs() < 1e-12,
            "{run:?}"
        );
        let mut wall = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut wall,
            None,
            (0.0, 1.0),
            (0.0, 2.0),
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        let out = Vec3::new(1.0, 0.0, 0.0);
        let along = Vec3::new(0.0, 1.0, 1.0).normalize();
        let run = face_run(&wall, (face, out), (start(&wall), &[]), along, band())
            .expect("a cylinder's wall");
        let far = 1.0_f64.sin() * 2.0_f64.sqrt();
        assert!((run.below().length() - far).abs() < 1e-12, "{run:?}");
    }

    /// The runs along `d` from a unit cylinder's lower rim, `from` round it, of
    /// its wall over `[0, to]` round and 2 high, its rims split at `cuts`,
    /// turned 40 ways, so that rounding falls either way.
    fn turned_walls(to: f64, cuts: &[f64], (from, d): (f64, (f64, f64))) -> Vec<f64> {
        let tol = Tol::witness();
        let mut wall = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut wall,
            None,
            (0.0, to),
            (0.0, 2.0),
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let rims: Vec<_> = wall
            .edges()
            .map(|(edge, _)| edge)
            .filter(|&edge| !crate::census::edge_is_line(&wall, edge))
            .collect();
        assert_eq!(rims.len(), 2);
        for rim in rims {
            for &at in cuts {
                wall.split_edge(rim, at, tol).expect("inside the arc");
            }
        }
        let of = |k: u32| {
            let turn = geom_core::Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1.0, 2.0, 3.0),
                0.15 * f64::from(k),
            );
            let motion = geom_core::test_support::rigid(&turn, tol);
            let wall = crate::transform_rigid(&wall, &motion).expect("a turned wall");
            let (sin, cos) = from.sin_cos();
            let [out, along] = [
                Vec3::new(cos, sin, 0.0),
                Vec3::new(-sin * d.0, cos * d.0, d.1),
            ]
            .map(|v| turn.transform_vec(v).normalize());
            let start = wall
                .vertex_points()
                .find(|(_, p)| (*p - Point3::origin() - out).norm() < 1e-9)
                .expect("a vertex of the lower rim")
                .0;
            let run = face_run(&wall, (face, out), (start, &[]), along, band());
            run.expect("a cylinder's run").below().length()
        };
        (0..40).map(of).collect()
    }

    /// **The far side of a wall's rim bounds no run up the near side**: a wall
    /// most of the way round, its rims each three arcs, from the end of one up a
    /// ruling to the other rim, 2 away. The arc opposite stands a diameter
    /// behind, and is seen through the ray's start. Red where an edge on the far
    /// side is met: the run is then the rounding, or not known.
    #[test]
    fn a_wall_runs_past_the_far_side_of_its_own_rim() {
        for run in turned_walls(5.5, &[3.0, 1.0], (1.0, (0.0, 1.0))) {
            assert!((run - 2.0).abs() < 1e-12, "{run}");
        }
    }

    /// **A wall runs round no farther than its outline**, a radius away: where
    /// it goes on past, and where its end is on the outline, a hair short of it
    /// or a hair past, whose rounding falls each way. Red where a face whose near
    /// side the ray leaves by no edge has no run: it is then read as far as the
    /// probe goes.
    #[test]
    fn a_wall_runs_round_no_farther_than_its_outline() {
        let quarter = core::f64::consts::FRAC_PI_2;
        for to in [quarter, quarter - 1e-9, quarter + 1e-9, 2.5, 5.5] {
            for run in turned_walls(to, &[], (0.0, (1.0, 0.3))) {
                let most = 1.09_f64.sqrt();
                assert!(run > 1.0 - 1e-9 && run < most + 1e-9, "to {to}: {run}");
            }
        }
    }
}
