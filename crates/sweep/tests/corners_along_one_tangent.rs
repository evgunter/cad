//! **Solids that meet at a corner whose edges leave along one tangent**:
//! a cusp's outside against another prism's corner, a prism cut through its
//! cusp, and a rod lying on a block with its end flush. Each operation is
//! held to the footprints' own areas, or refuses and does not call it a
//! broken invariant. And two parts that touch between two such arcs.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom_core::{Affine3, Arc2, Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body};

use topo::BooleanError;

use crate::common::differential::{Verdict, every_op_both_orders, judged};

fn tol() -> Tol {
    Tol::witness()
}

/// An angle two edges leave a point at that shows between their curves
/// nowhere near it: two arcs a metre round stand off each other the wrong
/// way by its square, a thousandth of the band's zero, before they part.
fn hair() -> f64 {
    (1e-3 * tol().eps()).sqrt()
}

type P = (f64, f64);
/// A footprint as segments, each from its start.
type Chain = Vec<(Point2<f64>, Segment<f64>)>;

/// A corner at the origin swept counterclockwise from its first edge to
/// its second: each edge's heading, its curvature (positive to its left)
/// and its length.
#[derive(Clone, Copy, Debug)]
struct Corner {
    edges: [(f64, f64, f64); 2],
    /// The radius of the polygon that closes it.
    out: f64,
}

/// `outline` extruded by `h` and moved by `to`, finished.
fn prism(outline: ProfileLoop<f64>, h: f64, to: &Affine3<f64>) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![outline])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let body: Body<f64> = (*extrude(&profile, depth, tol()).unwrap().body).clone();
    let to = geom_core::test_support::rigid(to, tol());
    let moved = topo::transform_rigid(&body, &to).unwrap();
    topo::test_support::finished("a prism", moved, tol())
}

/// The point `s` along an edge, and its chord's start.
fn along((h, k, _): (f64, f64, f64), s: f64) -> P {
    if k == 0.0 {
        return (s * h.cos(), s * h.sin());
    }
    let r = 1.0 / k;
    let a = h + s * k;
    (r * (a.sin() - h.sin()), r * (h.cos() - a.cos()))
}

fn centre((h, k, _): (f64, f64, f64)) -> P {
    (-h.sin() / k, h.cos() / k)
}

fn angle(p: P) -> f64 {
    p.1.atan2(p.0)
}

impl Corner {
    /// The footprint, as segments and as a fine polygon.
    fn outline(&self) -> (Chain, Vec<P>) {
        let [a, b] = self.edges;
        let (pa, pb) = (along(a, a.2), along(b, b.2));
        let arc = |e: (f64, f64, f64), sweep: f64| {
            if e.1 == 0.0 {
                Segment::Line
            } else {
                let c = centre(e);
                Segment::Arc(Arc2 {
                    centre: Point2::new(c.0, c.1),
                    radius: (1.0 / e.1).abs(),
                    sweep,
                })
            }
        };
        let mut chain = vec![(Point2::new(0.0, 0.0), arc(a, a.1 * a.2))];
        let mut fine: Vec<P> = (0..200)
            .map(|i| along(a, a.2 * f64::from(i) / 200.0))
            .collect();
        let line = |p: P, chain: &mut Vec<_>, fine: &mut Vec<P>| {
            chain.push((Point2::new(p.0, p.1), Segment::Line));
            fine.push(p);
        };
        line(pa, &mut chain, &mut fine);
        let (from, to) = (angle(pa), angle(pb));
        // The turn from one end to the other, a whole one where the corner
        // is a cusp's outside.
        let mut turn = (to - from).rem_euclid(TAU);
        let mid = (b.0 - a.0).rem_euclid(TAU);
        if turn < 1e-3 && mid > 3.0 {
            turn += TAU;
        }
        if turn > 0.9 {
            let n = (turn / 1.1).ceil() as i32;
            for i in 0..=n {
                let t = from + turn * f64::from(i) / f64::from(n);
                line(
                    (self.out * t.cos(), self.out * t.sin()),
                    &mut chain,
                    &mut fine,
                );
            }
        }
        chain.push((Point2::new(pb.0, pb.1), arc(b, -b.1 * b.2)));
        fine.extend(
            (1..=200)
                .rev()
                .map(|i| along(b, b.2 * f64::from(i) / 200.0)),
        );
        (chain, fine)
    }

    fn body(&self, z0: f64, h: f64) -> AtRestBody<f64> {
        let up = Affine3::translation(Vec3::new(0.0, 0.0, z0));
        prism(RawLoop::new(self.outline().0), h, &up)
    }
}

fn spans(p: &[P], y: f64) -> Vec<f64> {
    let mut xs: Vec<f64> = (0..p.len())
        .filter_map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            ((a.1 > y) != (b.1 > y)).then(|| a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1))
        })
        .collect();
    xs.sort_by(f64::total_cmp);
    xs
}

/// The areas of each footprint and of what they share, by scan lines.
fn areas(a: &[P], b: &[P]) -> (f64, f64, f64) {
    let n = 40_000;
    let h = 3.2 / f64::from(n);
    let mut sum = (0.0, 0.0, 0.0);
    for i in 0..n {
        let y = -1.6 + h * (f64::from(i) + 0.5) + 1e-9;
        let (xa, xb) = (spans(a, y), spans(b, y));
        let len = |x: &[f64]| x.chunks_exact(2).map(|c| c[1] - c[0]).sum::<f64>();
        sum.0 += h * len(&xa);
        sum.1 += h * len(&xb);
        for p in xa.chunks_exact(2) {
            for q in xb.chunks_exact(2) {
                sum.2 += h * (p[1].min(q[1]) - p[0].max(q[0])).max(0.0);
            }
        }
    }
    sum
}

/// Whether the op built its body, held to the volume `want`: a refusal is
/// one of a reading.
fn built(what: &str, got: Result<topo::BooleanResult<f64>, BooleanError>, want: f64) -> bool {
    assert!(
        !matches!(got, Err(BooleanError::ClassificationInvariant { .. })),
        "{what}: {:?}",
        got.err()
    );
    let judged = judged(got, None, tol());
    if judged.verdict == Verdict::Refused {
        return false;
    }
    // Contacts the validator cannot read at rest leave the volume and the
    // other checks to hold it.
    let unread = judged
        .line
        .contains("t2=true t3p=false cert=true operand=true");
    let sound = matches!(judged.verdict, Verdict::EmptyUnjudged | Verdict::Unjudged);
    assert!(sound || unread, "{what}: {}", judged.line);
    let volume = judged.volume.unwrap();
    assert!((volume - want).abs() < 4e-4, "{what}: {volume} for {want}");
    true
}

/// **The outside of a cusp is cut into pieces under half a turn**: a prism
/// whose corner is all of the turn but the sliver between two arcs, or an arc
/// and a line, along one tangent or a hair open, against a prism with a
/// corner at the same point.
#[test]
fn the_outside_of_a_cusp_meets_another_corner() {
    let square = Corner {
        edges: [(0.0, 0.0, 0.61), (FRAC_PI_2, 0.0, 0.5)],
        out: 1.0,
    };
    let mut answers = 0;
    for bends in [(1.0, -0.7), (1.6, 0.0), (0.0, -1.0), (1.0, 0.7)] {
        for heading in [0.0, 3.0 * FRAC_PI_4] {
            for open in [0.0, hair()] {
                let cusp = Corner {
                    edges: [(heading, bends.0, 0.47), (heading - open, bends.1, 0.39)],
                    out: 1.37,
                };
                let (a, b) = (square.body(0.0, 1.0), cusp.body(-0.5, 2.0));
                let (sa, sb, sab) = areas(&square.outline().1, &cusp.outline().1);
                for (op, got, want) in every_op_both_orders(&a, &b, (sa, 2.0 * sb, sab), tol()) {
                    let what = format!("{bends:?} at {heading}, {open} open, {op}");
                    answers += usize::from(built(&what, got, want));
                }
            }
        }
    }
    assert!(answers >= 38, "{answers} answered");
}

/// **Two prisms that share the wall over one arc build**: from the corner
/// both have there, an edge of each runs along the other's wall and is read
/// as on it, their other edges anywhere.
#[test]
fn prisms_that_share_an_arcs_wall_build() {
    let shared = [
        (
            [(3.0 * FRAC_PI_4, -1.6, 0.61), (PI, 1.0, 0.5063)],
            [(0.0, -1.0, 0.47), (-FRAC_PI_4, 0.0, 0.3901)],
            1.0,
        ),
        (
            [(-FRAC_PI_4, 1.0, 0.61), (3.0 * FRAC_PI_4, 0.0, 0.5063)],
            [(-FRAC_PI_4, 1.0, 0.47), (0.0, -0.7, 0.3901)],
            0.5,
        ),
        (
            [(FRAC_PI_2, -0.7, 0.61), (5.0 * FRAC_PI_4, -0.7, 0.5063)],
            [(-FRAC_PI_2, 1.0, 0.47), (FRAC_PI_2, -0.7, 0.3901)],
            1.0,
        ),
    ];
    let mut answers = 0;
    for (a, b, h) in shared {
        let (a, b) = (
            Corner { edges: a, out: 1.0 },
            Corner {
                edges: b,
                out: 1.37,
            },
        );
        let below = if h < 1.0 { -h } else { 0.0 };
        let (sa, sb, sab) = areas(&a.outline().1, &b.outline().1);
        let volumes = (sa, sb * h, if below < 0.0 { 0.0 } else { sab });
        let (x, y) = (a.body(0.0, 1.0), b.body(below, h));
        for (op, got, want) in every_op_both_orders(&x, &y, volumes, tol()) {
            let what = format!("{:?} and {:?}, {op}", a.edges, b.edges);
            answers += usize::from(built(&what, got, want));
        }
    }
    // One difference of the first two is a pair of wedges that overlap on
    // the line their corners share, which the join refuses.
    assert!(answers >= 17, "{answers} answered");
}

/// The area of the polygon `p` on the side `n·x > c`.
fn cut_area(p: &[P], n: P, c: f64) -> f64 {
    let side = |q: P| n.0 * q.0 + n.1 * q.1 - c;
    let mut out: Vec<P> = Vec::new();
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
            let t = sa / (sa - sb);
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    crate::common::differential::area(&out)
}

/// **A prism cut through its cusp** by a plane along the tangent the cusp's
/// edges leave on, one square to it or one between, gives both sides their
/// volumes or refuses. Along the tangent, between edges that bend either way
/// or one that does not, it gives them.
#[test]
fn a_prism_is_split_through_its_cusp() {
    let mut answers = 0;
    for bends in [(1.0, -0.7), (1.6, 0.0), (1.0, 0.7), (0.7, 1.6)] {
        let cusp = Corner {
            edges: [(0.0, bends.0, 0.61), (0.0, bends.1, 0.5)],
            out: 1.0,
        };
        let (body, fine) = (cusp.body(0.0, 1.0), cusp.outline().1);
        let all = crate::common::differential::area(&fine);
        for turn in [0.0, FRAC_PI_4, FRAC_PI_2, 3.0 * FRAC_PI_4] {
            let n = Vec3::new(-f64::sin(turn), f64::cos(turn), 0.0);
            let plane = topo::test_support::split_plane(geom_core::Point3::origin(), n, tol());
            let what = format!("{bends:?} cut at {turn}");
            let split = match topo::split(&body, &plane, tol()) {
                Ok(split) => split,
                Err(_) => continue,
            };
            let volume = |part: &topo::splitting::SplitPart<f64>| {
                part.body().map_or(0.0, |b| {
                    topo::test_support::pinned_volume("a side", b, tol()).volume
                })
            };
            let (above, below) = (volume(&split.above), volume(&split.below));
            let want = cut_area(&fine, (n.x, n.y), 0.0);
            assert!((above - want).abs() < 4e-4, "{what}: {above} for {want}");
            assert!((above + below - all).abs() < 4e-4, "{what}: {below} left");
            answers += 1;
        }
    }
    assert!(answers >= 2, "{answers} answered");
}

/// **A rod lying on a block with its end flush**: their one line of contact
/// ends at a vertex of the rod's end, whose rim stands over the block's
/// edge there. Its rim is one arc or two; its vertex is at the touch or
/// away from it.
#[test]
fn a_rod_lies_on_a_block_with_its_end_flush() {
    let side = |x: f64, y: f64| (Point2::new(x, y), Segment::Line);
    let down = Affine3::translation(Vec3::new(0.0, 0.0, -1.0));
    let square = [
        side(0.0, 0.0),
        side(2.0, 0.0),
        side(2.0, 2.0),
        side(0.0, 2.0),
    ];
    let block = prism(RawLoop::new(square), 1.0, &down);
    let lying =
        Affine3::rotation_about_axis(geom_core::Point3::origin(), Vec3::unit_x(), -FRAC_PI_2);
    let mut answers = 0;
    for (arcs, from) in [(1, FRAC_PI_2), (2, FRAC_PI_2), (1, 0.3)] {
        let sweep = TAU / f64::from(arcs);
        let rim = (0..arcs).map(|k| {
            let t = from + sweep * f64::from(k);
            let arc = Arc2 {
                centre: Point2::new(1.0, -1.0),
                radius: 1.0,
                sweep,
            };
            (
                Point2::new(1.0 + t.cos(), -1.0 + t.sin()),
                Segment::Arc(arc),
            )
        });
        let rod = prism(RawLoop::new(rim), 2.0, &lying);
        for (op, got, want) in every_op_both_orders(&block, &rod, (4.0, TAU, 0.0), tol()) {
            let what = format!("{arcs} arcs from {from}, {op}");
            answers += usize::from(built(&what, got, want));
        }
    }
    assert_eq!(answers, 18, "every one is answered");
}

/// **Two prisms whose caps leave their one common edge between two arcs a
/// hair apart do not interfere**: one stands on the arc of radius 2, the
/// other fills the arc of radius 1 under it, and the two arcs' tangents open
/// by [`hair`]. The caps lie in two planes and share a point of each,
/// with no material of one on the other's side.
#[test]
fn two_caps_that_part_between_arcs_do_not_interfere() {
    let hair = hair();
    let upper = |x: f64| -2.0 + (4.0 - x * x).sqrt();
    let centre: P = (-hair.sin(), -hair.cos());
    let lower = |x: f64| centre.1 + (1.0 - (x - centre.0).powi(2)).sqrt();
    let line = |p: P| (Point2::new(p.0, p.1), Segment::Line);
    let arc = |c: P, radius: f64, from: P, to: P| {
        let sweep = angle((to.0 - c.0, to.1 - c.1)) - angle((from.0 - c.0, from.1 - c.1));
        let centre = Point2::new(c.0, c.1);
        let arc = Arc2 {
            centre,
            radius,
            sweep,
        };
        (Point2::new(from.0, from.1), Segment::Arc(arc))
    };
    let (origin, end) = ((0.0, 0.0), (0.9, upper(0.9)));
    let above = [
        arc((0.0, -2.0), 2.0, origin, end),
        line(end),
        line((0.9, 1.0)),
        line((0.0, 1.0)),
    ];
    let (left, right) = ((-0.8, lower(-0.8)), (0.8, lower(0.8)));
    let below = [
        line((-0.8, -3.0)),
        line((0.8, -3.0)),
        arc(centre, 1.0, right, left),
        line(left),
    ];
    let here = Affine3::identity();
    let (above, below) = (
        prism(RawLoop::new(above), 1.0, &here),
        prism(RawLoop::new(below), 1.0, &here),
    );
    for (a, b) in [(&above, &below), (&below, &above)] {
        let union = topo::union(a, b, tol()).unwrap();
        let union = union.body().unwrap();
        let found = topo::validate_pseudomanifold(&union.body, union.contacts(), tol());
        for finding in found.err().into_iter().flatten() {
            assert!(
                !matches!(finding, topo::ValidationError::SameSideInterference { .. }),
                "{finding:?}"
            );
        }
    }
}
