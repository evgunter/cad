//! **How far a face runs along a direction from a vertex of its boundary**
//! ([`face_run`]): its first exit.

use geom::Conic as _;
use geom_core::{Decide, Point3, Vec3, structure_ascends, structure_nonzero};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::live::{EdgeView, Proven, UncheckedLoop};

/// **How far `face` runs from `vertex` along the unit `d`**, strictly
/// inside the face there and in its tangent plane of unit normal `n`: the
/// least distance at which the ray meets an edge of the face's boundary, seen
/// square to that plane, bounded from both sides. `None` where that is not
/// known: an edge whose meeting is not placed ahead of the vertex for every
/// value it stands for, as a curved one that leaves the vertex is not, but for
/// a circle in a planar face.
///
/// A line edge with an end at the vertex's point meets the ray there alone
/// and is passed over, as are the null edges a Boolean has hung at it. Which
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
    let zero = T::zero();
    let below = |x: T| structure_ascends(x, zero);
    let above = |x: T| structure_ascends(zero, x);
    let p = body.resolve_vertex_point(vertex, Proven);
    let at = body.resolve_vertex_point_key(vertex, Proven);
    let flat = crate::face_normal::face_plane(body, face).is_some();
    let axes = (n.cross(d), d);
    // The least the ray can run, the least of the meetings every value has,
    // and the farthest of those only some may have.
    let (mut least, mut met, mut farthest) = (None, None, None);
    let keep = |held: &mut Option<T>, t: T, of: fn(T, T) -> T| {
        *held = Some(held.map_or(t, |x| of(x, t)));
    };
    for read in body.unchecked_face_boundary(body.face(face)?.record()) {
        // loop-discard: audited — a lone vertex bounds no part of the face, and the ray, leaving a vertex of a cycle, runs past it (`UncheckedLoop::Lone`)
        let UncheckedLoop::Cycle(cycle) = read.ok()? else {
            continue;
        };
        for he in cycle {
            let half = body.half_edges.get(he)?;
            if crate::null::is_placeholder(body, half.edge) {
                continue;
            }
            let ends = [half.start, body.half_edge_end(he)?];
            let leaves = ends
                .map(|v| body.resolve_vertex_point_key(v, Proven))
                .contains(&at);
            let edge = if crate::census::edge_is_line(body, half.edge) {
                if leaves {
                    continue;
                }
                Beside::line(ends.map(|v| body.resolve_vertex_point(v, Proven) - p), axes)
            } else if leaves {
                let edge = body.proven_edge(half.edge);
                let forward = he == edge.record().he_plus;
                let starts = body.resolve_vertex_point_key(half.start, Proven) == at;
                Beside::leaving(edge, forward == starts, d).filter(|_| flat)?
            } else {
                Beside::curve(body, body.proven_edge(half.edge), p, axes)?
            };
            let (left, right) = edge.across;
            if above(left) || below(right) || below(edge.along.1) {
                continue;
            }
            if !above(edge.along.0) {
                return None;
            }
            keep(&mut least, edge.along.0, T::min);
            if edge.placed && below(left) && above(right) {
                keep(&mut met, edge.along.0, T::min);
            } else {
                keep(&mut farthest, edge.along.1, T::max);
            }
        }
    }
    geom_brep::LeverBounds::first_exit(least?, met, farthest)
}

/// An edge as the ray sees it: its least and greatest distance to the ray's
/// side, and the nearest and farthest it can meet the ray, from the ray's
/// start.
struct Beside<T> {
    across: (T, T),
    along: (T, T),
    /// Whether the two of `along` are the one place its line meets the ray.
    placed: bool,
}

impl<T: Decide> Beside<T> {
    fn line([u, v]: [Vec3<T>; 2], (across, d): (Vec3<T>, Vec3<T>)) -> Self {
        let [(su, tu), (sv, tv)] = [u, v].map(|x| (x.dot(across), x.dot(d)));
        let ends = (tu.min(tv), tu.max(tv));
        let placed = structure_nonzero(sv - su);
        let along = if placed {
            let t = ((tu * sv - tv * su) / (sv - su)).max(ends.0).min(ends.1);
            (t, t)
        } else {
            ends
        };
        Self {
            across: (su.min(sv), su.max(sv)),
            along,
            placed,
        }
    }

    /// A curved edge by its cover, which can stand past it either way. `None`
    /// where it has none.
    fn curve(
        body: &Body<T>,
        edge: EdgeView<'_, T>,
        p: Point3<T>,
        (across, d): (Vec3<T>, Vec3<T>),
    ) -> Option<Self> {
        // cover-reader: two-sided — a curved edge of a face, as a ray in its tangent plane can meet it: a looser cover meets a ray the edge misses, or meets it nearer, and bounds the face's run (`face_run`) from below by less; the bound from above is the farthest meeting any edge can have, so the run lies between the two whatever the cover adds
        let cover = crate::cover::edge_cover_linked(body, edge).ok()?;
        Some(Self {
            across: cover.range_along(p, across),
            along: cover.range_along(p, d),
            placed: false,
        })
    }

    /// A circle in the ray's plane that leaves the ray's start, at the edge's
    /// own `start` or its end: it meets the ray again, if the edge runs so far,
    /// at the end of the chord it cuts off it, twice the way to its centre
    /// along the ray. `None` for another curve.
    fn leaving(edge: EdgeView<'_, T>, start: bool, d: Vec3<T>) -> Option<Self> {
        let curve = edge.certified()?;
        let (t0, t1) = curve.params();
        let to_centre =
            curve
                .carrier()
                .as_circle()?
                .second_derivative_at(if start { t0 } else { t1 });
        let chord = T::from_f64(2.0) * to_centre.dot(d);
        Some(Self {
            across: (T::zero(), T::zero()),
            along: (chord, chord),
            placed: false,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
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

    /// **A corner's divider runs as far as its face**, whatever its edges
    /// reach: the notched prism's cap at its straight corner to the far edge,
    /// 2 away, where the shorter edge reaches 0.75, and at the notch's corner
    /// to the square's, where it reaches 0.5. A half disc's cap runs from its
    /// arc's start along the chord to the arc. From a cylinder wall's corner,
    /// whose rim leaves it bending off the ray's plane, no run is known.
    #[test]
    fn a_corners_divider_runs_as_far_as_its_face() {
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
        let run = face_run(&body, (cap, up), start(&body), into).expect("a circle's chord");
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
        let run = face_run(&wall, (face, out), start(&wall), along);
        assert!(run.is_none(), "{run:?}");
    }
}
