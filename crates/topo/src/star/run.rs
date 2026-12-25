//! **How far a face runs along a direction from a vertex of its boundary**
//! ([`face_run`]): its first exit.

use geom::cover::ParamWindow;
use geom::{Conic as _, Curve3};
use geom_core::{Decide, Point3, Vec3, structure_ascends, structure_nonzero};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::live::{EdgeView, Proven, UncheckedLoop};

/// **How far `face` runs from `vertex` along the unit `d`**, strictly
/// inside the face there and in its tangent plane of unit normal `n`: the
/// least distance at which the ray meets an edge of the face's boundary, seen
/// square to that plane, bounded from both sides. `None` where that is not
/// known: an edge whose meeting is not placed ahead of the vertex for every
/// value it stands for, or a curved one that leaves the vertex and is not read
/// ([`Beside::leaving`]).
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
                let far = body.resolve_vertex_point(ends[usize::from(starts)], Proven);
                match Beside::leaving(edge, (forward == starts, far), (p, axes), flat)? {
                    Some(edge) => edge,
                    None => continue,
                }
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
            if edge.met {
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
    /// Whether every value the ray and the edge stand for meets it, at the one
    /// place that the two of `along` are.
    met: bool,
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
        let (left, right) = (su.min(sv), su.max(sv));
        let zero = T::zero();
        Self {
            across: (left, right),
            along,
            met: placed && structure_ascends(left, zero) && structure_ascends(zero, right),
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
            met: false,
        })
    }

    /// A curved edge that leaves the ray's start, at its own `start` or its
    /// end, and runs to the vertex at `far`, where it meets the ray again:
    /// `Some(None)` where it does not, and `None` where that is not read. Read
    /// for a circle and an ellipse ([`Self::conic`]) and for a spline
    /// ([`Self::spline`]).
    ///
    /// The side of the ray that it ends on is `far`'s, which the edge after it
    /// starts from: a ray through that vertex is not passed over by both.
    fn leaving(
        edge: EdgeView<'_, T>,
        (start, far): (bool, Point3<T>),
        (p, axes): (Point3<T>, (Vec3<T>, Vec3<T>)),
        flat: bool,
    ) -> Option<Option<Self>> {
        let curve = edge.certified()?;
        let (t0, t1) = curve.params();
        let at = if start { t0 } else { t1 };
        let jet = match curve.carrier() {
            Curve3::Circle(c) => (c.derivative_at(at), c.second_derivative_at(at)),
            Curve3::Ellipse(e) => (e.derivative_at(at), e.second_derivative_at(at)),
            spline => {
                let mut nets = spline.spline_nets(ParamWindow::new(t0, t1))?;
                if !start {
                    nets.reverse();
                    nets.iter_mut().for_each(|net| net.reverse());
                }
                return Self::spline(&nets, far, p, axes);
            }
        };
        let away = if start { jet.0 } else { -jet.0 };
        Self::conic((away, jet.1), far - p, axes, flat)
    }

    /// A circle or an ellipse that leaves the ray's start with velocity `v`
    /// and second derivative `c`, the way to its centre, and ends `far` from
    /// it, a turn on at most: at `φ` of its parameter it stands off the start
    /// by `v·sin φ + c·(1 − cos φ)`, whose side of the ray is
    /// `2·sin(φ/2)·(a·cos(φ/2) + b·sin(φ/2))` with `a` and `b` the two's own.
    /// So it is back on the ray's line once in a turn, where the bracket
    /// vanishes, and has not been where it ends on the side it left by. A
    /// curved face's (`flat` false) that comes back is seen folded over itself,
    /// and is not read.
    fn conic(
        (v, c): (Vec3<T>, Vec3<T>),
        far: Vec3<T>,
        (across, d): (Vec3<T>, Vec3<T>),
        flat: bool,
    ) -> Option<Option<Self>> {
        let zero = T::zero();
        let sides = [v, c, far].map(|x| x.dot(across));
        // Each side by the one it leaves by.
        let [a, b, end] = if structure_ascends(zero, sides[0]) {
            sides
        } else if structure_ascends(sides[0], zero) {
            sides.map(|x| -x)
        } else {
            return None;
        };
        if structure_ascends(zero, end) {
            return Some(None);
        }
        let size = (a.powi(2) + b.powi(2)).sqrt();
        let (a, b) = (a / size, b / size);
        let t = T::from_f64(2.0) * a * (c.dot(d) * a - v.dot(d) * b);
        flat.then_some(Some(Self {
            across: (zero, zero),
            along: (t, t),
            met: structure_ascends(end, zero),
        }))
    }

    /// A spline that leaves the ray's start and ends at `far`, by its pieces'
    /// nets from there. The first piece never comes back to the ray's line
    /// where every point of its net but the start lies on one side of it;
    /// `None` where they do not. The others are read as covers are
    /// ([`Self::curve`]), each with the end of the one before.
    fn spline(
        nets: &[Vec<Point3<T>>],
        far: Point3<T>,
        p: Point3<T>,
        (across, d): (Vec3<T>, Vec3<T>),
    ) -> Option<Option<Self>> {
        let zero = T::zero();
        let range = |net: &[Point3<T>], along: Vec3<T>| {
            net.iter()
                .map(|&q| (q - p).dot(along))
                .map(|x| (x, x))
                .reduce(|(lo, hi), (x, _)| (lo.min(x), hi.max(x)))
        };
        let astride = |net: &[Point3<T>]| {
            let (left, right) = range(net, across)?;
            Some(!structure_ascends(zero, left) && !structure_ascends(right, zero))
        };
        let (first, rest) = nets.split_first()?;
        if astride(first.get(1..)?)? {
            return None;
        }
        let mut before = *first.last()?;
        let mut met: Option<(T, T)> = None;
        for net in rest.iter().map(Vec::as_slice).chain([[far].as_slice()]) {
            let piece: Vec<_> = core::iter::once(before)
                .chain(net.iter().copied())
                .collect();
            before = *net.last()?;
            if astride(&piece)? {
                let (x, y) = range(&piece, d)?;
                met = Some(met.map_or((x, y), |(lo, hi)| (lo.min(x), hi.max(y))));
            }
        }
        Some(met.map(|along| Self {
            across: (zero, zero),
            along,
            met: false,
        }))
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

    /// **A circle or an ellipse that leaves the vertex is met at its chord**,
    /// where it runs so far, and not where it ends before; an ellipse's in the
    /// middle of its long side at twice its short radius, and askew where its
    /// own equation says. Red with a circle's chord for both, with the edge
    /// taken to turn however short it is, or with it read backwards.
    #[test]
    fn a_conic_is_met_at_its_chord_if_it_runs_so_far() {
        use core::f64::consts::PI;
        // x = 2·cos θ, y = sin θ, from (0, −1) at θ = −π/2.
        let axes = |x: f64, y: f64| {
            let d = Vec3::new(x, y, 0.0).normalize();
            (Vec3::new(0.0, 0.0, 1.0).cross(d), d)
        };
        let up = Vec3::new(0.0, 1.0, 0.0);
        let far = |away: f64, span: f64| Vec3::new(2.0 * away * span.sin(), 1.0 - span.cos(), 0.0);
        let met = |away: f64, span: f64, (x, y): (f64, f64)| {
            let v = Vec3::new(2.0 * away, 0.0, 0.0);
            Beside::conic((v, up), far(away, span), axes(x, y), true)
                .expect("the ray is off the edge")
                .map(|e| e.along.0)
        };
        let whole = 2.0 * PI;
        for away in [1.0, -1.0] {
            assert!((met(away, whole, (0.0, 1.0)).unwrap() - 2.0).abs() < 1e-12);
            // (t, t − 1)/√2 on x²/4 + y² = 1: 5t²/4 = 2t.
            let askew = met(away, whole, (1.0, 1.0)).unwrap();
            assert!((askew - 1.6 * 2.0_f64.sqrt()).abs() < 1e-12, "{askew}");
        }
        // The point (1.6, 0.6) is past θ = 0, a quarter turn on.
        assert!(met(1.0, 0.5 * PI, (1.0, 1.0)).is_none());
        assert!(met(1.0, 0.75 * PI, (1.0, 1.0)).is_some());
        assert!(met(-1.0, 0.75 * PI, (1.0, 1.0)).is_none());
        // Seen folded, a curved face's is not read; one that ends before is.
        let v = Vec3::new(2.0, 0.0, 0.0);
        let folded = |span| Beside::conic((v, up), far(1.0, span), axes(0.0, 1.0), false);
        assert!(folded(1.5 * PI).is_none());
        assert!(matches!(folded(0.5 * PI), Some(None)));
    }

    /// **Over a box of directions a conic's chord encloses each one's**, and is
    /// met by all of them only where each is within the edge's span.
    #[test]
    fn a_boxed_direction_meets_a_conic_where_each_of_its_values_does() {
        fn met<T: Decide>(x: T, span: f64) -> Option<Beside<T>> {
            let at = |x: f64, y: f64| Vec3::new(fixture(x), fixture(y), T::zero());
            let d = Vec3::new(x, T::one(), T::zero()).normalize();
            let axes = (at(0.0, 0.0) + Vec3::new(-d.y, d.x, T::zero()), d);
            let far = at(2.0 * span.sin(), 1.0 - span.cos());
            Beside::conic((at(2.0, 0.0), at(0.0, 1.0)), far, axes, true)
                .expect("the ray is off the edge")
        }
        // Back on the ray at a half turn along (0, 1), and sooner to its right.
        for (lo, hi, span, all) in [(-0.2, 0.3, 4.5, true), (-0.2, 0.3, 3.0, false)] {
            let boxed = met(Interval::from_bounds(lo, hi), span).expect("some meet it");
            assert_eq!(boxed.met, all, "{span}");
            for i in 0..=20 {
                let own = met(lo + (hi - lo) * f64::from(i) / 20.0, span);
                assert!(own.is_some() || !all, "{span}: {i}");
                if let Some(own) = own {
                    let (least, most) = (boxed.along.0.lo(), boxed.along.1.hi());
                    assert!(least <= own.along.0 && own.along.0 <= most, "{span}: {i}");
                }
            }
        }
    }

    /// **A ray that ends on the vertex between two edges leaves by it**, askew
    /// ellipses from end to end of a long axis, whichever of the two its
    /// rounding puts the ray on. Red where each arc says for itself whether it
    /// runs so far: both can round to not.
    #[test]
    fn a_ray_through_the_vertex_between_two_arcs_is_met() {
        for k in 0..200 {
            let turn = 0.01 + 0.03 * f64::from(k);
            let (x, y) = (
                Vec3::new(turn.cos(), turn.sin(), 0.0),
                Vec3::new(-turn.sin(), turn.cos(), 0.0),
            );
            let d = (x * 0.9).normalize();
            let axes = (Vec3::new(0.0, 0.0, 1.0).cross(d), d);
            let chord = [1.0, -1.0].map(|way| {
                Beside::conic((y * way, x * 0.45), x * 0.9, axes, true)
                    .expect("the ray is off the edge")
                    .map(|e| e.along.0)
            });
            let least = chord.into_iter().flatten().reduce(f64::min);
            assert!((least.expect("an arc meets it") - 0.9).abs() < 1e-12);
        }
    }

    /// **A spline that leaves the vertex is met no nearer than its nets**, and
    /// not at all where they stay on one side; one whose first net does not is
    /// not read. Red where the first net's own start counts, or where only the
    /// first is read.
    #[test]
    fn a_spline_is_met_no_nearer_than_its_nets() {
        let zero = Point3::new(0.0, 0.0, 0.0);
        let axes = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let net = |pts: &[(f64, f64)]| {
            pts.iter()
                .map(|&(x, y)| Point3::new(x, y, 0.0))
                .collect::<Vec<_>>()
        };
        let first = net(&[(0.0, 0.0), (1.0, 0.5), (1.5, 1.0)]);
        let read = |nets: &[Vec<Point3<f64>>]| {
            let far = *nets.last().unwrap().last().unwrap();
            Beside::spline(nets, far, zero, axes).map(|e| e.map(|e| e.along))
        };
        let off = net(&[(1.5, 1.0), (1.0, 2.0)]);
        let back = net(&[(1.0, 2.0), (0.5, 2.5), (-1.0, 3.0)]);
        assert_eq!(read(&[first.clone(), off.clone()]), Some(None));
        assert_eq!(read(&[first, off, back]), Some(Some((2.0, 3.0))));
        assert_eq!(read(&[net(&[(0.0, 0.0), (1.0, 0.5), (-1.0, 1.0)])]), None);
    }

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
    /// arc's start along the chord to the arc. A cylinder wall runs from its
    /// corner to its far ruling, as its tangent plane sees it, and not back to
    /// the rim that leaves the corner, seen edge-on.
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
        let run = face_run(&wall, (face, out), start(&wall), along).expect("a cylinder's wall");
        let far = 1.0_f64.sin() * 2.0_f64.sqrt();
        assert!((run.below().length() - far).abs() < 1e-12, "{run:?}");
    }
}
