//! **How far a planar face runs along a direction from a vertex of its
//! boundary** ([`face_run`]): its first exit.

use geom_core::{Decide, Vec3, structure_ascends, structure_nonzero};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::live::{Proven, UncheckedLoop};

/// **How far `face` runs from `vertex` along the unit `d`**, strictly
/// inside the face there and in its plane of unit normal `n`: the least
/// distance at which the ray meets an edge of the face's boundary, bounded
/// from both sides. `None` where that is not known: a face off a plane, an
/// edge that is no line, or an edge whose meeting is not placed ahead of the
/// vertex for every value it stands for.
///
/// An edge with an end at the vertex's point meets the ray there alone and
/// is passed over, as are the null edges a Boolean has hung at it. Which
/// edges the ray meets is structure ([`structure_ascends`]) and is decided
/// against no band: one that some values meet and some miss bounds the run
/// from below and not from above, and a ray through a corner of the
/// boundary, grazing it or leaving by it, is bounded from below there.
pub(super) fn face_run<T: Decide>(
    body: &Body<T>,
    (face, n): (FaceKey, Vec3<T>),
    vertex: VertexKey,
    d: Vec3<T>,
) -> Option<geom_brep::LeverBounds<T>> {
    crate::face_normal::face_plane(body, face)?;
    let zero = T::zero();
    let below = |x: T| structure_ascends(x, zero);
    let above = |x: T| structure_ascends(zero, x);
    let p = body.resolve_vertex_point(vertex, Proven);
    let at = body.resolve_vertex_point_key(vertex, Proven);
    let across = n.cross(d);
    // The least the ray can run, the least of the meetings every value has,
    // and the farthest of those only some may have.
    let (mut least, mut met, mut farthest) = (None, None, None);
    let keep = |held: &mut Option<T>, t: T, of: fn(T, T) -> T| {
        *held = Some(held.map_or(t, |x| of(x, t)));
    };
    for read in body.unchecked_face_boundary(body.face(face)?.record()) {
        let UncheckedLoop::Cycle(cycle) = read.ok()? else {
            continue;
        };
        for he in cycle {
            let half = body.half_edges.get(he)?;
            let ends = [half.start, body.half_edge_end(he)?];
            let keys = ends.map(|v| body.resolve_vertex_point_key(v, Proven));
            if keys.contains(&at) || crate::null::is_placeholder(body, half.edge) {
                continue;
            }
            if !crate::census::edge_is_line(body, half.edge) {
                return None;
            }
            let [u, v] = ends.map(|v| body.resolve_vertex_point(v, Proven) - p);
            let [(su, tu), (sv, tv)] = [u, v].map(|x| (x.dot(across), x.dot(d)));
            let (nearest, last) = (tu.min(tv), tu.max(tv));
            if (above(su) && above(sv)) || (below(su) && below(sv)) || below(last) {
                continue;
            }
            // Where the edge's line meets the ray, no nearer and no farther
            // than the edge runs; an edge along the ray, from its near end.
            let t = if structure_nonzero(sv - su) {
                ((tu * sv - tv * su) / (sv - su)).max(nearest).min(last)
            } else {
                nearest
            };
            if below(t) {
                continue;
            }
            if !above(t) {
                return None;
            }
            keep(&mut least, t, T::min);
            if (below(su) && above(sv)) || (above(su) && below(sv)) {
                keep(&mut met, t, T::min);
            } else {
                keep(&mut farthest, last, T::max);
            }
        }
    }
    let (least, bound) = (least?, met.or(farthest)?);
    let of = geom_core::Lever::of_consumed_extent;
    Some(if met.is_some() && farthest.is_none() {
        geom_brep::LeverBounds::Exact(of(least))
    } else {
        geom_brep::LeverBounds::Between {
            below: of(least),
            above: of(bound),
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::star::Star;
    use crate::test_support_fixtures::{Prism, prism_z};
    use geom_brep::LeverBounds;
    use geom_core::test_support::{RawEnds as _, fixture};
    use geom_core::{Band, Interval, Tol};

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

    fn notched<T: Decide + crate::props::AtRestPolicy>() -> Prism<T> {
        prism_z(&NOTCHED, 0.0, 1.0, Tol::witness())
    }

    /// The run of the notched prism's cap from corner `k` along `(x, y)`.
    fn from_corner<T: Decide + crate::props::AtRestPolicy>(
        p: &Prism<T>,
        k: usize,
        (x, y): (T, T),
    ) -> Option<LeverBounds<T>> {
        let d = Vec3::new(x, y, T::zero()).normalize();
        let z = Vec3::new(T::zero(), T::zero(), T::one());
        face_run(&p.body, (p.top_face, z), p.top[k], d)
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

    /// **A run that is not known is `None`**, and the walk's straight corner
    /// alone asks for one. The notched prism's cap at its straight corner
    /// runs to the far edge, 2 away, where the shorter of its edges reaches 0.75; a reflex
    /// corner's divider has no run. A half disc's cap has a curved edge, and
    /// a run toward it is not known.
    #[test]
    fn a_straight_corners_divider_runs_as_far_as_its_face() {
        let p = notched::<f64>();
        let band = Band::linear(Tol::witness()).unwrap();
        let tips = crate::sector_shape::SlitTips::of(&p.body);
        let runs = |k: usize| {
            let star = Star::walk(&p.body, p.top[k], &tips, band).unwrap();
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
        assert_eq!(runs(5), vec![(0.5, None)]);
        let (body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, Tol::witness());
        let (corner, _) = body
            .vertex_points()
            .find(|(_, p)| p.x > 0.5)
            .expect("the arc's start");
        let into = Vec3::new(-1.0, 1.0, 0.0).normalize();
        let run = face_run(&body, (cap, Vec3::new(0.0, 0.0, 1.0)), corner, into);
        assert!(run.is_none(), "{run:?}");
    }
}
