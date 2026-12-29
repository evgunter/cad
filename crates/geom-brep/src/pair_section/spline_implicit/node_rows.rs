//! **The node and touch rows** (C5, NURBS × implicit stage 3b): a node
//! decided on the classification's sweep is listed with its point, the
//! wall's normal, its two lines and its sector side, read off the
//! Hessian that decided it; its arcs are read whole, each carried on to
//! the node and naming the ray it leaves along (C2's node end); a touch
//! beside arcs is listed with them. Each row names the mutant that turns
//! it red, and runs at the run's ε (the suite runs 1e-9, 1e-6 and 1e-12).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::pair_section::spline_implicit::NurbsSectionRead;
use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::sweep::{self, Sweep};
use super::{Bracketed, Listing, SplineImplicitPose};
use crate::intersect::SectionError;
use crate::pair_section::{
    ComponentShape, Components, NodeLine, PairSection, PairSide, RaySense, SectionNode,
    SectionRead, SsiLane, pair_section,
};
use crate::ssi::SsiTube;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's tolerance forms a band")
}

fn pt(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// The level plane `z = h`.
fn level(h: f64) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(pt(0.5, 0.5, h), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// Binomial coefficient, `0` where `k > n`.
fn choose(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

/// The Bernstein coefficients, of degree `c.len() − 1`, of the
/// polynomial `Σ c_k t^k` over `[0, 1]`.
fn bernstein(c: &[f64]) -> Vec<f64> {
    let n = c.len() - 1;
    (0..=n)
        .map(|i| (0..=i).map(|k| choose(i, k) / choose(n, k) * c[k]).sum())
        .collect()
}

/// The monomial coefficients of `A(s·t + o)`, `A` given by its own.
fn compose(a: &[f64], s: f64, o: f64) -> Vec<f64> {
    let mut out = vec![0.0; a.len()];
    for (k, &ak) in a.iter().enumerate() {
        // (s t + o)^k
        for (j, slot) in out.iter_mut().enumerate().take(k + 1) {
            *slot += ak * choose(k, j) * s.powi(j as i32) * o.powi((k - j) as i32);
        }
    }
    out
}

/// **A separable graph wall** `z = A(x(u)) + B(y(v))` over `[0, 1]²`,
/// `x = x0 + sx·u`, `y = y0 + sy·v`, `A` and `B` given by their monomial
/// coefficients in `x` and `y`: of degree `A`'s in `u`, `B`'s in `v`.
fn separable(a: &[f64], (x0, sx): (f64, f64), b: &[f64], (y0, sy): (f64, f64)) -> Surface<f64> {
    let (pu, pv) = (a.len() - 1, b.len() - 1);
    let au = bernstein(&compose(a, sx, x0));
    let bv = bernstein(&compose(b, sy, y0));
    let knots = |p: usize| {
        let mut k = vec![0.0; p + 1];
        k.extend(vec![1.0; p + 1]);
        KnotVector::clamped(k, p).unwrap()
    };
    let control = (0..=pu)
        .flat_map(|i| {
            let (au, bv) = (&au, &bv);
            (0..=pv).map(move |j| {
                pt(
                    x0 + sx * i as f64 / pu as f64,
                    y0 + sy * j as f64 / pv as f64,
                    au[i] + bv[j],
                )
            })
        })
        .collect();
    let n = (pu + 1) * (pv + 1);
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(knots(pu), knots(pv), control, vec![1.0; n]).unwrap(),
    ))
}

/// **The cross saddle** `z = 4(x − ½)(y − ½)` over `[0, 1]²`: its zero
/// lines `x = ½` and `y = ½` cross at the centre and reach the four sides
/// at their middles.
fn cross() -> Surface<f64> {
    cross_charted(false)
}

/// **The cross saddle over a chart run either way**: with `flipped`, `x`
/// falls as `u` rises, so the wall's normal `S_u × S_v` is `−z` and the
/// chart's Hessian reads the same sector sign against the opposite
/// normal.
fn cross_charted(flipped: bool) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let a = [-0.5, 0.0, 0.5];
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            let x = if flipped {
                1.0 - 0.5 * i as f64
            } else {
                0.5 * i as f64
            };
            pt(x, 0.5 * j as f64, 4.0 * (x - 0.5) * a[j])
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap(),
    ))
}

/// **The oblique saddle** `z = 2(x − ½)² − 4(y − ½)²`, its zero lines
/// `y − ½ = ±(x − ½)/√2` reaching the sides `x = 0` and `x = 1` inside
/// them.
fn oblique() -> Surface<f64> {
    separable(
        &[0.5, -2.0, 2.0],
        (0.0, 1.0),
        &[-1.0, 4.0, -4.0],
        (0.0, 1.0),
    )
}

/// The section `pair_section` builds of `a` and `b` through the march.
fn built(a: &Surface<f64>, b: &Surface<f64>) -> Result<PairSection<f64>, SectionError> {
    match pair_section(a, b, None, Some(SsiLane::marched()), band())? {
        SectionRead::Built(s) => Ok(s),
        SectionRead::Elsewhere(_) => panic!("a spline × implicit pair is built here"),
    }
}

/// The arcs of a counted section with an end at node `n`, each with the
/// ray it leaves along there, in its index order.
fn ends_at(s: &PairSection<f64>, n: usize) -> Vec<(usize, NodeLine, RaySense)> {
    let Components::Counted(c) = s.components() else {
        panic!("a counted section: {:?}", s.components());
    };
    let mut out = Vec::new();
    for (k, comp) in c.iter().enumerate() {
        if let ComponentShape::Open { ends } = comp.shape {
            for e in ends.nodes.both().into_iter().flatten() {
                if e.node == n {
                    out.push((k, e.line, e.sense));
                }
            }
        }
    }
    out
}

/// Whether component `k`'s start, rather than its end, is at a node.
fn ends_at_start(c: &[crate::pair_section::SectionComponent<f64>], k: usize) -> bool {
    match c[k].shape {
        ComponentShape::Open { ends } => ends.nodes.start.is_some(),
        _ => panic!("an open arc"),
    }
}

/// The wall's height over the chart's `(x, y)` along the zero set, read
/// at the point `p` of the plane `z = 0`: a separable graph's `z` there.
fn on_cross(p: Point3<f64>) -> f64 {
    4.0 * (p.x - 0.5) * (p.y - 0.5)
}

/// **A node lists its lines, its side and its four arcs.** The cross
/// saddle against `z = 0`: the centre is a node decided Zero. The value
/// lists it at `(½, ½, 0)` with the wall's normal `+z`, its lines the
/// chart's axes, the second turned from the first counterclockwise about
/// the normal, and the wall above the plane in sector 0 (where
/// `(x − ½)(y − ½) > 0`). Its four arcs each run from a side's middle to
/// the node and name the ray from the node toward that side, the four
/// rays each claimed once, one node-joined set of the four, a tangency
/// decided Zero, every arc carried to the node: its span ends at the
/// node's point leaving along its ray, its last box the node's. With the plane asked second the
/// wall is the first surface and the side is read so; over a chart run
/// the other way the normal is `−z` and the side is read along it. Red against the
/// lines read in the wrong turn, the side bit read without `∇f·n`, a
/// ray matched as the runner-up, and the march run through the node's
/// box.
#[test]
fn a_node_lists_its_lines_side_and_four_arcs() {
    for (flipped, plane_first, wall) in [
        (false, true, PairSide::Second),
        (false, false, PairSide::First),
        (true, true, PairSide::Second),
        (true, false, PairSide::First),
    ] {
        let (p, w) = (level(0.0), cross_charted(flipped));
        let s = if plane_first {
            built(&p, &w)
        } else {
            built(&w, &p)
        }
        .unwrap_or_else(|e| panic!("plane first {plane_first}: {e:?}"));
        let [node] = s.nodes() else {
            panic!("one node: {:?}", s.nodes());
        };
        assert!(
            node.point.distance(pt(0.5, 0.5, 0.0)) <= 1e-9,
            "{:?}",
            node.point
        );
        let up = if flipped { -1.0 } else { 1.0 };
        assert!(
            node.normal.dot(Vec3::unit_z()) * up > 1.0 - 1e-12,
            "flipped {flipped}: the wall's own normal: {:?}",
            node.normal
        );
        for l in node.lines {
            assert!(
                l.z.abs() <= 1e-12 && (l.x.abs() > 1.0 - 1e-12 || l.y.abs() > 1.0 - 1e-12),
                "a line along a chart axis: {l:?}"
            );
        }
        assert!(
            node.lines[0].cross(node.lines[1]).dot(node.normal) > 0.0,
            "the second line counterclockwise from the first: {:?}",
            node.lines
        );
        // Sector 0, between the two positive rays: the wall's height there.
        let mid = pt(0.5, 0.5, 0.0) + (node.lines[0] + node.lines[1]) * 0.1;
        let wall_above = on_cross(mid) * node.normal.z > 0.0;
        assert_eq!(
            node.above,
            Some(if wall_above { wall } else { wall.other() }),
            "flipped {flipped}, plane first {plane_first}: the side in sector 0, along the \
             node's normal"
        );
        let ends = ends_at(&s, 0);
        assert_eq!(ends.len(), 4, "four arc ends at the node: {ends:?}");
        let mut rays: Vec<usize> = ends
            .iter()
            .map(|&(_, l, sense)| SectionNode::<f64>::ray_index(l, sense))
            .collect();
        rays.sort_unstable();
        assert_eq!(rays, [0, 1, 2, 3], "each ray claimed once");
        let Components::Counted(c) = s.components() else {
            unreachable!()
        };
        for &(k, l, sense) in &ends {
            // The arc's witness lies on the side of the node its ray
            // points to.
            let toward = c[k].witness.unwrap() - node.point;
            assert!(
                toward.dot(node.ray(l, sense)) > 0.0,
                "arc {k} names the ray toward its side: {toward:?}"
            );
            // Carried to the node: its span ends at the node's point,
            // leaving along the ray it names, its pad read box by box
            // with the node's own box last.
            let crate::pair_section::ClassCarrier::Fitted(arc) = &c[k].carrier else {
                panic!("arc {k} is carried: {:?}", c[k].carrier);
            };
            let arc = arc.as_ref().as_ref().expect("arc carried to its node");
            let starts = ends_at_start(c, k);
            let t = if starts { arc.span.0 } else { arc.span.1 };
            assert!(
                arc.carrier.eval(t).distance(node.point) <= 1e-9,
                "arc {k} ends at the node: {:?}",
                arc.carrier.eval(t)
            );
            let leaving = arc.carrier.ders1(t).1 * if starts { 1.0 } else { -1.0 };
            assert!(
                leaving.normalize().dot(node.ray(l, sense)) > 0.99,
                "arc {k} leaves along its ray: {leaving:?}"
            );
            let held = if starts {
                arc.boxes.first()
            } else {
                arc.boxes.last()
            };
            assert_eq!(
                held.and_then(|b| b.node),
                Some(0),
                "arc {k}'s last box is the node's: {:?}",
                arc.boxes
            );
            assert!(
                arc.boxes.iter().filter(|b| b.node.is_some()).count() == 1,
                "one node box"
            );
        }
        assert_eq!(s.node_sets().len(), 1, "{:?}", s.node_sets());
        assert_eq!(s.node_sets()[0].arcs, [0, 1, 2, 3]);
        assert!(
            s.tangency()
                .is_some_and(|z| z.decision.name() == NurbsSectionRead::CriticalValue.erased()),
            "{:?}",
            s.tangency()
        );
    }
}

/// **An oblique node's lines are its null lines.** The oblique saddle
/// against `z = 0`: the node's lines are the zero lines
/// `y − ½ = ±(x − ½)/√2`, not the chart's axes, so each line's point a
/// tenth from the node stands on the wall's zero set, and each arc's
/// witness on the ray it names. Red against a null direction read off
/// the other root.
#[test]
fn an_oblique_nodes_lines_are_its_null_lines() {
    let s = built(&level(0.0), &oblique()).unwrap();
    let [node] = s.nodes() else {
        panic!("one node: {:?}", s.nodes());
    };
    for l in node.lines {
        let q = node.point + l * 0.1;
        let z = 2.0 * (q.x - 0.5).powi(2) - 4.0 * (q.y - 0.5).powi(2);
        assert!(
            z.abs() <= 1e-9,
            "a line off the zero set: {l:?} reads {z:e}"
        );
    }
    assert_eq!(ends_at(&s, 0).len(), 4);
}

/// **A loop through a node names both its ends.** The lemniscate of
/// Gerono `y² = x² − x⁴`, the zero set of `z = x⁴ − x² + y²` over
/// `x ∈ [−1.2, 1.2]`, `y ∈ [−1, 1]`: two loops leave the node at the
/// origin and return to it, no side reached. Each loop is an arc with both
/// ends at the node, the two ends naming two different rays, the four rays
/// claimed once between them, one node-joined set. Red against the node
/// box left out of the march (each loop closes on its seed through the
/// node and certifies nowhere) and against a between-node arc never traced
/// from its seeds. At ε 1e-11, red against a loop whose first seed's
/// samples refuse it not marched again from its next
/// (`crate::ssi::handle`'s `at_the_tube`).
#[test]
fn a_loop_through_a_node_names_both_its_ends() {
    let wall = separable(
        &[0.0, 0.0, -1.0, 0.0, 1.0],
        (-1.2, 2.4),
        &[0.0, 0.0, 1.0],
        (-1.0, 2.0),
    );
    let s = built(&level(0.0), &wall).unwrap();
    let [node] = s.nodes() else {
        panic!("one node: {:?}", s.nodes());
    };
    assert!(
        node.point.distance(pt(0.0, 0.0, 0.0)) <= 1e-9,
        "{:?}",
        node.point
    );
    let ends = ends_at(&s, 0);
    assert_eq!(ends.len(), 4, "{ends:?}");
    let mut arcs: Vec<usize> = ends.iter().map(|e| e.0).collect();
    arcs.dedup();
    assert_eq!(
        arcs.len(),
        2,
        "two loops, each with both ends at the node: {ends:?}"
    );
    let mut rays: Vec<usize> = ends
        .iter()
        .map(|&(_, l, sense)| SectionNode::<f64>::ray_index(l, sense))
        .collect();
    rays.sort_unstable();
    assert_eq!(rays, [0, 1, 2, 3]);
    assert_eq!(s.node_sets().len(), 1);
    witnessed_rays(&s, node);
}

/// Each arc end at `node` names the ray toward its own arc: the arc's
/// witness lies on that ray's side of the node. Red against an end's
/// sense read the other way (a start read as an end), where a loop's two
/// ends trade rays.
fn witnessed_rays(s: &PairSection<f64>, node: &SectionNode<f64>) {
    let Components::Counted(c) = s.components() else {
        panic!("a counted section: {:?}", s.components());
    };
    for (k, l, sense) in ends_at(s, 0) {
        let toward = c[k].witness.unwrap() - node.point;
        assert!(
            toward.dot(node.ray(l, sense)) > 0.0,
            "arc {k}'s end names the ray ({l:?}, {sense:?}) away from its witness {toward:?}"
        );
    }
}

/// **The touch-and-arc wall**: `z = k(A(x) + B(y))` over `[0, 1]²`,
/// `k = 2`, `B(y) = −(y − ½)²`, and `A` the quadratic spline with a knot at
/// `x = ½`: `−(x − 0.3)²` before it and `4x² − 4.4x + 1.16` after, which
/// meet with one slope there. Its top at `(0.3, ½)` touches `z = 0`, and
/// past `x ≈ 0.66` it rises through `z = 0` in an arc from the side
/// `v = 0` to `v = 1`.
fn touch_and_arc() -> Surface<f64> {
    let k = 2.0;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    // A's spline coefficients: its blossoms at (0,0), (0,½), (½,1), (1,1);
    // the Greville abscissae 0, ¼, ¾, 1.
    let (a, xs) = ([-0.09, 0.06, -0.14, 0.76], [0.0, 0.25, 0.75, 1.0]);
    let b = [-0.25, 0.25, -0.25];
    let control = (0..12)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            pt(xs[i], 0.5 * j as f64, k * (a[i] + b[j]))
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap(),
    ))
}

/// **A touch beside an arc is listed with it.** The touch-and-arc wall
/// against `z = 0`: its top touches the plane, its Hessian definite, and
/// an arc crosses the wall from the side `v = 0` to `v = 1`. The section
/// is the arc and the touch, a point witnessed at the top, a tangency
/// decided Zero, no pinch. The sweep finds the touch's cells enclosed,
/// so the pair is read through `Sweep::Enclosing`. Red against an
/// enclosing section read without its points, the touch's box not read
/// as a region by the accounting, and the box not grown.
#[test]
fn a_touch_beside_an_arc_is_listed_with_it() {
    let s = built(&level(0.0), &touch_and_arc()).unwrap_or_else(|e| panic!("{e:?}"));
    let Components::Counted(c) = s.components() else {
        panic!("{:?}", s.components());
    };
    let points: Vec<_> = c
        .iter()
        .filter(|c| c.shape == ComponentShape::Point)
        .collect();
    assert!(
        matches!(points.as_slice(), [p] if p.witness.is_some_and(|w| w.distance(pt(0.3, 0.5, 0.0)) <= 1e-6)),
        "one touch at the top: {c:?}"
    );
    assert_eq!(
        c.iter()
            .filter(|c| matches!(c.shape, ComponentShape::Open { .. }))
            .count(),
        1,
        "the arc beside it: {c:?}"
    );
    assert!(s.nodes().is_empty());
    assert!(
        s.tangency()
            .is_some_and(|z| z.decision.name() == NurbsSectionRead::CriticalValue.erased()),
        "{:?}",
        s.tangency()
    );
}

/// The cross saddle under the level plane.
fn crossed() -> (Surface<f64>, SplineImplicitPose<f64>) {
    let p = level(0.0);
    let pose = SplineImplicitPose::of(&p, &cross()).unwrap();
    (p, pose)
}

/// The cross saddle's decided points and its outcome, read as the
/// classification reads them.
fn crossing(
    (p, pose): &(Surface<f64>, SplineImplicitPose<f64>),
) -> (Vec<sweep::Critical>, super::Whole<'_>) {
    let reading = crate::ImplicitSection::of(p, pose.net(), pose.domain(), band()).unwrap();
    let Sweep::LoopFree(decided) = sweep::sweep(
        reading.boxes(),
        reading.form(),
        reading.account_floor(),
        band(),
        pose.ball().certified_diameter(),
    ) else {
        panic!("the cross saddle is swept loop-free");
    };
    let out = super::Whole::read(reading, |r| super::read_crossing(r, &decided)).unwrap();
    (decided, out)
}

/// The listing of `out` as it stands, with `decided` handed in.
fn listing(
    pose: &SplineImplicitPose<f64>,
    decided: &[sweep::Critical],
    out: &super::Whole<'_>,
) -> Result<PairSection<f64>, SectionError> {
    let pivot = pose.pivot();
    let form = crate::ssi::residual::ImplicitForm::of(&pivot.plane)
        .unwrap()
        .lifted(pivot.lift);
    let none = vec![None; decided.len()];
    let listing = Listing {
        decided,
        witnesses: &none,
    };
    let partner = Bracketed {
        surface: &pivot.plane,
        form: &form,
    };
    let nodes = super::placed_nodes(pose, Some(&listing), band())?;
    super::listed_once(pose, partner, out, (Some(&listing), &nodes), band())
}

/// **A node not placed within the band refuses by name.** The cross
/// saddle's node, its point enclosure read wider than the band's zero, or
/// not certified (its width NaN): the listing refuses `NurbsSectionRead::NodeBox`
/// rather than list a node it has not placed. Red against the width left
/// unread, and against a NaN width read as within the zero.
#[test]
fn a_node_not_placed_within_the_band_refuses() {
    for width in [2.0 * band().zero(), f64::NAN] {
        let read = crossed();
        let (mut decided, out) = crossing(&read);
        if let Some(frame) = decided[0].node.as_mut() {
            frame.width = width;
        }
        let got = listing(&read.1, &decided, &out);
        assert!(
            matches!(got, Err(SectionError::Pinched { predicate }) if predicate == NurbsSectionRead::NodeBox.erased()),
            "{width}: {got:?}"
        );
    }
}

/// **A node whose rays are not each claimed once refuses by name.** The
/// cross saddle's reading with one of its arcs listed twice: two ends
/// claim one ray, and the listing refuses `NurbsSectionRead::NodeRay`; with one arc
/// dropped, a ray is unclaimed, and it refuses the same. Red against a
/// doubled claim kept, and against the four-claim check skipped.
#[test]
fn a_node_whose_rays_are_not_each_claimed_once_refuses() {
    for edit in ["doubled", "dropped"] {
        let read = crossed();
        let (decided, mut out) = crossing(&read);
        match edit {
            "doubled" => {
                let again = out.out.branches[0].clone();
                out.out.branches.push(again);
            }
            _ => {
                out.out.branches.pop();
            }
        }
        let got = listing(&read.1, &decided, &out);
        assert!(
            matches!(got, Err(SectionError::Pinched { predicate }) if predicate == NurbsSectionRead::NodeRay.erased()),
            "{edit}: {got:?}"
        );
    }
}

/// **A touch beside components that reach a side crosses them.** The
/// bowl `z = −2(x − ½)² − 2(y − ½)²` against `z = 0` is swept loop-free
/// with its top a touch decided Zero. Alone it is listed beside nothing
/// (the classification's loop-free listing); with any side reached it
/// is read whole with its box handed in, its arcs listed with it. The
/// touch-and-arc wall reaches the listing through `Sweep::Enclosing`,
/// so this is the row that reads `crosses`'s touch arm on a loop-free
/// sweep. Red against a touch beside ends left to the loop-free
/// listing.
#[test]
fn a_touch_beside_reaching_components_crosses_them() {
    use crate::pair_section::ChartReach;
    use crate::ssi::{ChartAxis, ChartEnd, ChartSide};
    let bowl = separable(
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
    );
    let p = level(0.0);
    let pose = SplineImplicitPose::of(&p, &bowl).unwrap();
    let reading = crate::ImplicitSection::of(&p, pose.net(), pose.domain(), band()).unwrap();
    let Sweep::LoopFree(decided) = sweep::sweep(
        reading.boxes(),
        reading.form(),
        reading.account_floor(),
        band(),
        pose.ball().certified_diameter(),
    ) else {
        panic!("the bowl is swept loop-free");
    };
    assert!(
        matches!(decided.as_slice(), [c] if c.kind == sweep::Kind::Touch),
        "{decided:?}"
    );
    assert!(!super::crosses(&decided, ChartReach::default()));
    for fixed in [ChartAxis::U, ChartAxis::V] {
        for end in [ChartEnd::Low, ChartEnd::High] {
            assert!(
                super::crosses(&decided, ChartReach::side(ChartSide { fixed, end })),
                "a side reached: {fixed:?} {end:?}"
            );
        }
    }
}

/// **A biquadratic wall over a linear chart**: `z = Σ m[k][l] u^k v^l`
/// over `[0, 1]²`, at `(x, y) = chart(u, v)`, which is affine, so the
/// control points' `(x, y)` are the chart at the Greville abscissae.
fn biquad(m: [[f64; 3]; 3], chart: impl Fn(f64, f64) -> (f64, f64)) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    // The Bernstein coefficient (i, j) of u^k v^l: (C(i,k)/C(2,k))·(C(j,l)/C(2,l)).
    let w = |i: usize, k: usize| choose(i, k) / choose(2, k);
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            let z = (0..3)
                .flat_map(|k| (0..3).map(move |l| (k, l)))
                .map(|(k, l)| w(i, k) * w(j, l) * m[k][l])
                .sum();
            #[allow(clippy::cast_precision_loss)]
            let (x, y) = chart(0.5 * i as f64, 0.5 * j as f64);
            pt(x, y, z)
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap(),
    ))
}

/// The monomial coefficients in `(u, v)` of `k·(α₁X + β₁Y)(α₂X + β₂Y)`,
/// `X = u − ½ + s(v − ½)`, `Y = v − ½`: a node at the centre on the lines
/// `αX + βY = 0`, over a chart sheared by `s`.
fn two_lines(k: f64, [(a1, b1), (a2, b2)]: [(f64, f64); 2], s: f64) -> [[f64; 3]; 3] {
    // A linear form αX + βY in (u, v): constant, u and v coefficients.
    let line = |a: f64, b: f64| {
        [
            [a * (-0.5 - 0.5 * s) - 0.5 * b, a * s + b, 0.0],
            [a, 0.0, 0.0],
            [0.0; 3],
        ]
    };
    let (p, q) = (line(a1, b1), line(a2, b2));
    let mut out = [[0.0; 3]; 3];
    for i in 0..2 {
        for j in 0..2 {
            for k2 in 0..2 {
                for l in 0..2 {
                    out[i + k2][j + l] += k * p[i][j] * q[k2][l];
                }
            }
        }
    }
    out
}

/// **A generic node is listed.** Nodes whose lines are not the chart's
/// axes nor symmetric about them, at the run's ε: `2(Y − 1.5X)(Y + 1.5X)`
/// and `2(Y − 1.5X)(Y + 0.4X)`, the cross saddle `4XY` over a chart
/// sheared by `0.2` (`x = u + 0.2(v − ½)`), and the first under a sphere
/// of radius 100 resting on the node. Each lists one node and its four
/// arcs, every ray claimed once, each end naming the ray toward its own
/// arc. Red against the node ends' spans left ungraded (`Ends::graded`):
/// one span from the side to the node's box straddles in limb 3's tube.
#[test]
fn a_generic_node_is_listed() {
    let plain = |u: f64, v: f64| (u, v);
    let crossing = biquad(two_lines(2.0, [(-1.5, 1.0), (1.5, 1.0)], 0.0), plain);
    let leaning = biquad(two_lines(2.0, [(-1.5, 1.0), (0.4, 1.0)], 0.0), plain);
    let sheared = biquad(two_lines(4.0, [(1.0, 0.0), (0.0, 1.0)], 0.2), |u, v| {
        (u + 0.2 * (v - 0.5), v)
    });
    let ball = Surface::Sphere {
        frame: geom::Frame::new(pt(0.5, 0.5, 100.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(100.0, geom_core::Tol::witness()),
    };
    for (what, partner, wall) in [
        ("lines at ±1.5", level(0.0), &crossing),
        ("lines at 1.5 and −0.4", level(0.0), &leaning),
        ("a sheared chart", level(0.0), &sheared),
        ("under a sphere", ball, &crossing),
    ] {
        let s = built(&partner, wall).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let [node] = s.nodes() else {
            panic!("{what}: one node: {:?}", s.nodes());
        };
        let mut rays: Vec<usize> = ends_at(&s, 0)
            .iter()
            .map(|&(_, l, sense)| SectionNode::<f64>::ray_index(l, sense))
            .collect();
        rays.sort_unstable();
        assert_eq!(rays, [0, 1, 2, 3], "{what}: each ray claimed once");
        witnessed_rays(&s, node);
    }
}

/// **A unit-scale node is listed.** Against `z = 0`: the cross saddle
/// `(x − ½)(y − ½)` and the oblique saddle `(x − ½)² − 2(y − ½)²` over
/// `[0, 1]²`, and the saddle `(x − ½)² − (y − ½)²` over `[0, 1] × [0.1,
/// 0.9]`, each of whose nodes holds many floor cells within the band.
/// Each lists one node at `(½, ½, 0)` and its four arcs, every ray
/// claimed once, each end naming the ray toward its own arc. Red at
/// ε 1e-6 against a point decided over a box the operator was still
/// narrowing at its round limit (the node's frame reads wider than the
/// band places, `NurbsSectionRead::NodeBox`).
#[test]
fn a_unit_scale_node_is_listed() {
    for (what, wall) in [
        (
            "the cross",
            biquad(two_lines(1.0, [(1.0, 0.0), (0.0, 1.0)], 0.0), |u, v| (u, v)),
        ),
        (
            "the oblique",
            separable(
                &[0.25, -1.0, 1.0],
                (0.0, 1.0),
                &[-0.5, 2.0, -2.0],
                (0.0, 1.0),
            ),
        ),
        (
            "the stretched chart",
            separable(
                &[0.25, -1.0, 1.0],
                (0.0, 1.0),
                &[-0.25, 1.0, -1.0],
                (0.1, 0.8),
            ),
        ),
    ] {
        let s = built(&level(0.0), &wall).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let [node] = s.nodes() else {
            panic!("{what}: one node: {:?}", s.nodes());
        };
        assert!(
            node.point.distance(pt(0.5, 0.5, 0.0)) <= 1e-9,
            "{what}: the node at the centre: {:?}",
            node.point
        );
        let mut rays: Vec<usize> = ends_at(&s, 0)
            .iter()
            .map(|&(_, l, sense)| SectionNode::<f64>::ray_index(l, sense))
            .collect();
        rays.sort_unstable();
        assert_eq!(rays, [0, 1, 2, 3], "{what}: each ray claimed once");
        witnessed_rays(&s, node);
    }
}

/// `4Y(Y − X tan θ)` on the unit wall: a node at its centre on two lines
/// `deg` degrees apart.
fn two_lines_apart(deg: f64) -> Surface<f64> {
    let slope = deg.to_radians().tan();
    let lines = [(0.0, 1.0), (-slope, 1.0)];
    biquad(two_lines(4.0, lines, 0.0), |u, v| (u, v))
}

/// **A node on two near lines is listed, each of its four rays claimed
/// once**: 45° and 10° apart, and 5° at ε 1e-6, where a ray's sector is as
/// narrow as the end box of a long span beside it. Red against a ray read
/// on the first spans alone (`NodeRay`): the arcs' spans are halved for it.
#[test]
fn a_node_on_two_near_lines_is_listed() {
    let wide = Tol::witness().eps() >= 1e-6;
    for deg in [45.0, 10.0].into_iter().chain(wide.then_some(5.0)) {
        let s = built(&level(0.0), &two_lines_apart(deg))
            .unwrap_or_else(|e| panic!("at {deg}°: {e:?}"));
        let [node] = s.nodes() else {
            panic!("at {deg}°, one node: {:?}", s.nodes());
        };
        assert!(node.point.distance(pt(0.5, 0.5, 0.0)) <= 1e-9, "{node:?}");
        let mut rays: Vec<usize> = ends_at(&s, 0)
            .iter()
            .map(|&(_, l, sense)| SectionNode::<f64>::ray_index(l, sense))
            .collect();
        rays.sort_unstable();
        assert_eq!(rays, [0, 1, 2, 3], "at {deg}°: each ray claimed once");
        witnessed_rays(&s, node);
    }
}

/// **A node the reading cannot account about reads as a tangency.**
/// Lines 5° apart in the chart: the sweep decides the node, and below ε
/// 1e-6, whose tubes are wide enough to hold those cells
/// ([`a_node_on_two_near_lines_is_listed`]), the accounting spends its
/// cells in the narrow sectors between the lines, so the section refuses as a pinch, which topo reads as a tangency, never as
/// an unaccounted pair
/// (`work/sectarms/a-spline-node-the-reading-cannot-account-for-reads-as-a-tangency.md`).
/// An arc's tube decided a sliver there is a pinch too, named by the
/// tube's transversality: read off the refusal itself, since no wall of
/// two lines measured here raises it. Red against either carried as an
/// unaccounted reading.
#[test]
fn a_node_the_reading_cannot_account_for_reads_as_a_tangency() {
    if Tol::witness().eps() < 1e-6 {
        let got = built(&level(0.0), &two_lines_apart(5.0));
        assert!(
            matches!(
                got,
                Err(SectionError::Pinched {
                    predicate
                }) if predicate == NurbsSectionRead::CriticalUnread.erased()),
            "{:?}",
            got.map(|s| s.nodes().len())
        );
    }
    let sliver = crate::ssi::SsiError::TubeStraddles {
        verdict: crate::recourse::Refused::Zero(crate::recourse::Classified {
            margin: geom_core::MarginDiag::value(0.0),
            band: band(),
            predicate: crate::SectionLimbRead::TubeTransversality.erased(),
        }),
        boxes: 1,
        stop: None,
    };
    let got = super::crossing_refused(sliver);
    assert!(
        matches!(
            got,
            SectionError::Pinched {
                predicate
            } if predicate == crate::SectionLimbRead::TubeTransversality.erased()),
        "{got:?}"
    );
}

/// **Two decided points whose boxes meet decline the sweep**
/// ([`sweep::overlapping`]): the bowl's touch beside a copy of it moved
/// half its box's width, and a copy moved clear of it. Red against the
/// overlap left undeclined.
#[test]
fn two_decided_boxes_that_meet_decline() {
    let bowl = separable(
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
    );
    let p = level(0.0);
    let pose = SplineImplicitPose::of(&p, &bowl).unwrap();
    let reading = crate::ImplicitSection::of(&p, pose.net(), pose.domain(), band()).unwrap();
    let Sweep::LoopFree(decided) = sweep::sweep(
        reading.boxes(),
        reading.form(),
        reading.account_floor(),
        band(),
        pose.ball().certified_diameter(),
    ) else {
        panic!("the bowl is swept loop-free");
    };
    let [top] = decided.as_slice() else {
        panic!("{decided:?}");
    };
    let moved = |by: f64| sweep::Critical {
        at: (top.at.0 + by, top.at.1),
        region: crate::ssi::exhaust::UvRect {
            u: (top.region.u.0 + by, top.region.u.1 + by),
            v: top.region.v,
        },
        ..*top
    };
    let width = top.region.u.1 - top.region.u.0;
    let near = moved(0.5 * width);
    assert_eq!(sweep::overlapping(&[*top, near]), Some(near.at));
    assert_eq!(sweep::overlapping(&[*top, moved(2.0 * width)]), None);
}

/// **An arc carried to its node reads its sites box by box** (C2's node
/// end). The cross saddle against `z = 0` carries its four arcs to the
/// node, each one's pad read box by box. A site at the node reads the
/// node; a site on the `+x` arc three node boxes out reads that arc
/// alone, though the arc's widest pad reaches the `+y` arc beside it; a
/// site in the node's box and off the node reads on the arcs whose boxes
/// there hold it, which share the node, and escalates on its distance
/// from it.
///
/// Red against: the pad read whole (the site three boxes out reads on
/// two arcs and escalates); and a site on two arcs that share a node,
/// off it, read on the last of them (`two-node-reading-arms-no-row-reaches`'s
/// m9: the box's site reads on an arc).
#[test]
fn an_arc_carried_to_its_node_reads_its_sites_box_by_box() {
    use crate::pair_section::{SiteReading, SiteRefusal};
    let s = built(&level(0.0), &cross()).expect("the cross reads");
    let carried = s
        .carry(Some(SsiLane::marched()), band())
        .expect("its four arcs carry to the node");
    let node = pt(0.5, 0.5, 0.0);
    let toward_x = carried
        .components()
        .iter()
        .position(|c| c.witness.x > 0.6)
        .expect("an arc toward +x");
    let arc = &carried.components()[toward_x];
    let node_box = arc
        .boxes
        .iter()
        .find(|b| b.node.is_some())
        .expect("the arc's node box");
    let h = 0.5 * (node_box.hi[0] - node_box.lo[0]);
    let out = node + Vec3::unit_x() * (3.0 * h);
    assert!(
        arc.pad > 2.0 * 3.0 * h,
        "the widest pad {} reaches the +y arc from {out:?}",
        arc.pad
    );
    match carried.site(out, band()) {
        Ok(SiteReading::OnArc(foot)) => assert_eq!(foot.component, toward_x),
        other => panic!("{out:?} reads on the +x arc alone: {other:?}"),
    }
    let inside = node + Vec3::unit_x() * (0.5 * h);
    assert!(
        matches!(carried.site(inside, band()), Err(SiteRefusal::Escalated(_))),
        "{inside:?} in the node's box escalates: {:?}",
        carried.site(inside, band())
    );
    assert!(matches!(
        carried.site(node, band()),
        Ok(SiteReading::AtNode(0))
    ));
}

/// **An edge through or short of a node is no node's at rest** (C2's
/// node end, re-read about the edge's end vertex): straight edges along
/// the cross's line `y = ½` from its rim, at the edge certificate's
/// door, each ending a centimetre, a millimetre or twenty band
/// escalations past the node, refuse: none is read as ending at the
/// node, whose box would waive the transverse enclosure over the stretch
/// where it straddles.
/// One ending a millimetre short of it certifies, an arc's end and no
/// node's.
///
/// Red against: the node's box read over the end span's reach, and the
/// end left unbound to the node.
#[test]
fn an_edge_through_or_short_of_a_node_is_no_nodes_at_rest() {
    use crate::certify::{EdgeCurve, EdgeCurveSpec, NurbsLane};
    use crate::description::{CurveSelector, EdgeDescriptionSpec, SurfacePair};
    use geom::{Curve3, NurbsCurve3};
    let (partner, wall) = (level(0.0), cross());
    let k1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    for (what, x_end) in [
        ("past by a centimetre", 0.51),
        ("past by a millimetre", 0.501),
        (
            "past by twenty band escalations",
            0.5 + 20.0 * band().escalate(),
        ),
    ] {
        let carrier = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(
                k1.clone(),
                vec![pt(0.0, 0.5, 0.0), pt(x_end, 0.5, 0.0)],
                vec![1.0; 2],
            )
            .unwrap(),
        ));
        let mut arena = slotmap::SlotMap::<crate::keys::SurfaceKey, Surface<f64>>::with_key();
        let (k_a, k_b) = (arena.insert(partner.clone()), arena.insert(wall.clone()));
        let edge = EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(k_a, k_b),
                    selector: CurveSelector::Witness(carrier.mid_point(0.0, 1.0)),
                },
                carrier: crate::StatedCurve::new(carrier.clone()),
                param_start: 0.0,
                param_end: 1.0,
            },
            carrier.eval(0.0),
            carrier.eval(1.0),
            move |k| arena.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        );
        assert!(edge.is_err(), "{what}: refuses at rest");
    }
    let short = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            k1,
            vec![pt(0.0, 0.5, 0.0), pt(0.499, 0.5, 0.0)],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let mut arena = slotmap::SlotMap::<crate::keys::SurfaceKey, Surface<f64>>::with_key();
    let (k_a, k_b) = (arena.insert(partner), arena.insert(wall));
    let edge = EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(k_a, k_b),
                selector: CurveSelector::Witness(short.mid_point(0.0, 1.0)),
            },
            carrier: crate::StatedCurve::new(short.clone()),
            param_start: 0.0,
            param_end: 1.0,
        },
        short.eval(0.0),
        short.eval(1.0),
        move |k| arena.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
        crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    );
    assert!(
        edge.is_ok(),
        "short by a millimetre: an arc's end certifies: {edge:?}"
    );
}

/// The cross saddle `k·XY` and the 78° node `k·(Y − 1.5X)(Y + 0.4X)`
/// over a chart scaled by `s`, and the lemniscate scaled by `s`, the
/// three node fixtures the scale rows read.
fn scaled(s: f64) -> [(&'static str, Surface<f64>); 2] {
    [
        (
            "the cross",
            biquad(two_lines(4.0 * s, [(1.0, 0.0), (0.0, 1.0)], 0.0), |u, v| {
                (s * u, s * v)
            }),
        ),
        (
            "the 78° node",
            biquad(
                two_lines(2.0 * s, [(-1.5, 1.0), (0.4, 1.0)], 0.0),
                |u, v| (s * u, s * v),
            ),
        ),
    ]
}

/// The lemniscate of [`a_loop_through_a_node_names_both_its_ends`],
/// scaled by `s`.
fn scaled_lemniscate(s: f64) -> Surface<f64> {
    separable(
        &[0.0, 0.0, -1.0 / s, 0.0, 1.0 / (s * s * s)],
        (-1.2 * s, 2.4 * s),
        &[0.0, 0.0, 1.0 / s],
        (-s, 2.0 * s),
    )
}

/// Every arc of the carried section `c` ends at `node` (within `tol`),
/// its node box its last box.
fn carried_to(
    what: &str,
    c: &crate::pair_section::CarriedSection<f64>,
    node: Point3<f64>,
    tol: f64,
) {
    for (k, arc) in c.components().iter().enumerate() {
        let [start, end] = arc.shape.nodes();
        let t = match (start, end) {
            (Some(_), _) => arc.span.0,
            (None, Some(_)) => arc.span.1,
            (None, None) => panic!("{what}: arc {k} ends at the node"),
        };
        assert!(
            arc.carrier.eval(t).distance(node) <= tol,
            "{what}: arc {k} is carried to the node: {:?}",
            arc.carrier.eval(t)
        );
        assert!(
            arc.boxes.iter().any(|b| b.node.is_some()),
            "{what}: arc {k}'s last box is the node's"
        );
    }
}

/// **A node is listed and carried to at every scale** (C2's node end,
/// C5): the cross and the 78° node over walls a hundredth, one and a
/// hundred units across each list one node and carry their four arcs to
/// it, at the run's ε. At a hundredth of a unit and ε 1e-6 the node's
/// settle reach is a quarter of the wall, and its box reaches past the
/// box the march entered.
///
/// Red against: no mutant measured. The node box read with one reading
/// of the Hessian over it (`node::NODE_BOX_SPLITS` 1) is green here at
/// each ε, as is every node, node-end and carry row but the rim-arc
/// carry row at 1e-12, which runs past 900 s there with eight parts as
/// well (`work/sectarms/the-node-boxs-hessian-splits-no-longer-earn-their-reads`).
#[test]
fn a_node_is_listed_and_carried_to_at_every_scale() {
    for s in [0.01, 1.0, 100.0] {
        for (what, wall) in scaled(s) {
            let what = format!("{what} at {s}");
            let built = built(&level(0.0), &wall).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let [node] = built.nodes() else {
                panic!("{what}: one node: {:?}", built.nodes());
            };
            let carried = built
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("{what}: carries: {e:?}"));
            assert_eq!(carried.components().len(), 4, "{what}: four arcs");
            carried_to(&what, &carried, node.point, 1e-9 * s.max(1.0));
        }
    }
}

/// The edge certificate of `carrier` over `(t0, t1)` as the
/// `Intersection` of `partner` and `wall`, at rest.
fn chord_at_rest(
    carrier: &geom::Curve3<f64>,
    (t0, t1): (f64, f64),
    (partner, wall): (&Surface<f64>, &Surface<f64>),
    extent: f64,
) -> Result<crate::certify::EdgeCurve<f64>, crate::certify::CertifyError> {
    use crate::certify::{EdgeCurve, EdgeCurveSpec, NurbsLane};
    use crate::description::{CurveSelector, EdgeDescriptionSpec, SurfacePair};
    let mut arena = slotmap::SlotMap::<crate::keys::SurfaceKey, Surface<f64>>::with_key();
    let (k_a, k_b) = (arena.insert(partner.clone()), arena.insert(wall.clone()));
    EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(k_a, k_b),
                selector: CurveSelector::Witness(carrier.mid_point(t0, t1)),
            },
            carrier: crate::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
        },
        carrier.eval(t0),
        carrier.eval(t1),
        move |k| arena.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
        crate::ReachBounds::exact(geom_core::test_support::fixture_lever(extent)),
        band(),
        NurbsLane::certified(),
    )
}

/// **A chord of a carried node arc certifies at rest** (C2's node end,
/// read again about the edge's end vertex): each of the four arcs the
/// cross and the 78° node carry to their node on a plane, and the cross
/// to its node on the sphere of radius 100 resting there, over its whole
/// span, the half that ends at the node and the tenth that does; against
/// the plane at walls a hundredth, one and a hundred units across. The
/// surfaces cross at an angle that falls to nothing at the node, so the
/// tenth's sample nearest it has a margin of 3e-4 of the wall, and the
/// smallest wall is `5e4 ε` across where that is more than a hundredth,
/// which holds that margin past the band: at ε 1e-6 the wall is 0.05 across
/// and the margin 1.56 times the band's edge. The wall's image of the arc is
/// built on the arc's own knots, graded toward the node as the trace graded
/// them, so its end span lies in the node's box as the trace's did, and the
/// tenth's tube ends in the node's box at the node's end and at no other.
///
/// Red against: the chord's tube reading no node at its ends (`node_ends`
/// giving none in `ssi::certify`), whose crossing bound at the node's end
/// then falls into the band. The image built on a uniform chain
/// (`carrier_image::chain` reading every carrier as a closed form) turns
/// the row red at ε 1e-6 alone, in the trace: a chord's own image is
/// refined until it fits, and certifies from that chain too.
#[test]
fn a_carried_node_arcs_chord_certifies_at_rest() {
    let mut poses: Vec<(String, f64, Surface<f64>, Surface<f64>)> = Vec::new();
    let small = 0.01_f64.max(5e4 * Tol::witness().eps());
    for s in [small, 1.0, 100.0] {
        for (what, wall) in scaled(s) {
            poses.push((format!("{what} at {s}"), s, level(0.0), wall));
        }
    }
    let ball = Surface::Sphere {
        frame: geom::Frame::new(pt(0.5, 0.5, 100.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(100.0, Tol::witness()),
    };
    poses.push(("the cross under a sphere".to_owned(), 1.0, ball, cross()));
    for (what, s, partner, wall) in &poses {
        let carried = built(partner, wall)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"))
            .carry(Some(SsiLane::marched()), band())
            .unwrap_or_else(|e| panic!("{what}: carries: {e:?}"));
        assert_eq!(carried.components().len(), 4, "{what}: four arcs");
        for (k, arc) in carried.components().iter().enumerate() {
            let (t0, t1) = arc.span;
            let [start, _] = arc.shape.nodes();
            // The chord's far end from the node, `share` of the span.
            let toward = |share: f64| match start {
                Some(_) => (t0, t0 + share * (t1 - t0)),
                None => (t1 - share * (t1 - t0), t1),
            };
            for (chord, span) in [
                ("whole", (t0, t1)),
                ("the node's half", toward(0.5)),
                ("the node's tenth", toward(0.1)),
            ] {
                let read = chord_at_rest(&arc.carrier, span, (partner, wall), *s);
                assert!(
                    read.is_ok(),
                    "{what}, arc {k}, {chord}: certifies at rest: {:?}",
                    read.err()
                );
            }
            let Surface::Nurbs(net) = wall else {
                unreachable!("the poses' walls are splines")
            };
            let tube = crate::edge_nurbs::spline_door(
                &arc.carrier,
                toward(0.1),
                crate::edge_nurbs::SplinePair::Residual { partner, wall: net },
                *s,
                band(),
                &|_| Ok(0.0),
            )
            .unwrap_or_else(|e| panic!("{what}, arc {k}: the limbs hold: {e:?}"))
            .1
            .tube;
            let SsiTube::Chart { nodes, .. } = tube else {
                panic!("{what}, arc {k}: proved on the wall's chart: {tube:?}");
            };
            assert_eq!(
                nodes.map(|n| n.is_some()),
                [start.is_some(), start.is_none()],
                "{what}, arc {k}: the tube ends in the node's box at the node alone"
            );
        }
    }
}

/// **A nearly osculating node is listed and carried to, and certified at
/// rest or escalated where the band ends**: the
/// unit sphere about `(0, 0, 1)` resting on `z = 0.505x² + 0.495y²` over
/// `[−0.1, 0.1]²`, whose curvatures at the node are within 1% of the
/// sphere's, so along its arcs the surfaces cross at a sine of about a
/// hundredth of the distance from the node in metres.
///
/// - The node is listed at the origin with its four arcs, each carried to
///   it, one a quadrant, and every point read of one is on both surfaces'
///   closed forms to ε.
/// - Below ε 1e-6 each arc's whole chord certifies at rest. At 1e-6 the
///   sine beside the node is in the band, and the chord escalates on it.
/// - An arc's end on the wall's side is placed at every ε down to 1e-12,
///   where `φ` changes by about 2e-15 over ε, less than its interval
///   arithmetic rounds by.
///
/// Red at the default ε against limb 3's transverse slope read at first
/// order alone (every window of the tube straddles, at every rung, and
/// the pair refuses `Pinched`), and against the accounting's cells read
/// on the wall's box alone (it runs out of cells). Red at 3e-12 against
/// a side's crossing left where its residual first settles, and at 1e-12
/// against that together with `φ` at a point read in intervals alone,
/// where either by itself still places the end.
#[test]
fn a_nearly_osculating_node_is_carried_to_and_certified_at_rest() {
    let wall = separable(
        &[0.0, 0.0, 0.505],
        (-0.1, 0.2),
        &[0.0, 0.0, 0.495],
        (-0.1, 0.2),
    );
    let ball = Surface::Sphere {
        frame: geom::Frame::new(pt(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let eps = Tol::witness().eps();
    let read = built(&ball, &wall).unwrap_or_else(|e| panic!("the pair is read: {e:?}"));
    let [node] = read.nodes() else {
        panic!("one node: {:?}", read.nodes());
    };
    assert!(
        node.point.distance(pt(0.0, 0.0, 0.0)) <= 1e-9,
        "the node is where the surfaces touch: {:?}",
        node.point
    );
    let carried = read
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("carries: {e:?}"));
    assert_eq!(carried.components().len(), 4, "four arcs");
    carried_to("the nearly osculating node", &carried, node.point, 1e-9);
    let mut quadrants = Vec::new();
    for (k, arc) in carried.components().iter().enumerate() {
        let (t0, t1) = arc.span;
        for i in 0..=400 {
            let p = arc.carrier.eval(t0 + (t1 - t0) * f64::from(i) / 400.0);
            let off_ball = (p.distance(pt(0.0, 0.0, 1.0)) - 1.0).abs();
            let off_wall = (p.z - 0.505 * p.x * p.x - 0.495 * p.y * p.y).abs();
            assert!(
                off_ball <= eps && off_wall <= eps,
                "arc {k} at {p:?}: {off_ball:e} off the ball, {off_wall:e} off the wall"
            );
        }
        let middle = arc.carrier.eval(0.5 * (t0 + t1));
        quadrants.push((middle.x > 0.0, middle.y > 0.0));
        let rest = chord_at_rest(&arc.carrier, arc.span, (&ball, &wall), 0.2);
        let in_band = |e: &crate::certify::CertifyError| {
            matches!(
                e,
                crate::certify::CertifyError::Escalated {
                    check: crate::certify::CertCheck::Transversality,
                    ..
                }
            )
        };
        assert!(
            rest.is_ok() || eps >= 1e-6 && rest.as_ref().is_err_and(in_band),
            "arc {k} at rest: {:?}",
            rest.err()
        );
    }
    quadrants.sort_unstable();
    quadrants.dedup();
    assert_eq!(quadrants.len(), 4, "an arc a quadrant");
}

/// A partner by the angle its stored frame is turned.
type Posed<'a> = &'a dyn Fn(f64) -> Surface<f64>;

/// **A pair certifies the same however its partner's frame is stored**: a
/// wall nearly osculating a 1 m sphere, one nearly osculating a 1 m
/// cylinder, and one nearly osculating a torus at its outer equator, each
/// with its partner's frame as posed and turned by 0.7 and 2.1 rad, the
/// sphere's about `(1, 2, 3)` through its centre and the other two's about
/// their own axis. Each is read and carried to its node, on two loops
/// for the sphere, whose fourth order closes them inside the wall, and on
/// four arcs for the others, and every chord certifies at rest. The curvatures differ by a thousandth on
/// the sphere, and by a hundredth on the others.
///
/// Red against the wall written along the partner's stored axes: the
/// sphere's turned frames then leave chords uncertified at rest. Red at
/// 1e-12 against a sphere's form read at a point through its stored frame:
/// the turned ones then refuse on the tube's margin.
#[test]
fn a_nearly_osculating_pair_certifies_however_its_partners_frame_is_stored() {
    let eps = Tol::witness().eps();
    if eps > 1e-8 {
        // The sphere's loops close within the band.
        return;
    }
    let frame = |origin, axis: Vec3<f64>, u: Vec3<f64>, (about, by): (Vec3<f64>, f64)| {
        let turn =
            geom_core::Affine3::rotation_about_axis(pt(0.0, 0.0, 0.0), about.normalize(), by)
                .linear;
        geom::Frame::new(origin, turn * axis, turn * u)
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let one = geom::Radius::fixture(1.0, Tol::witness());
    let ball = |by| Surface::Sphere {
        frame: frame(pt(0.0, 0.0, 1.0), z, x, (Vec3::new(1.0, 2.0, 3.0), by)),
        radius: one,
    };
    let drum = |by| Surface::Cylinder {
        frame: frame(pt(0.0, 0.0, 1.0), y, x, (y, by)),
        radius: one,
    };
    let ring = |by| Surface::Torus {
        frame: frame(pt(0.0, 0.0, 2.5), y, x, (y, by)),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    let wall = |a: f64, b: f64| separable(&[0.0, 0.0, a], (-0.1, 0.2), &[0.0, 0.0, b], (-0.1, 0.2));
    let kinds: [(&str, Posed<'_>, Surface<f64>, usize); 3] = [
        ("the sphere", &ball, wall(0.5005, 0.4995), 2),
        ("the cylinder", &drum, wall(0.505, -0.005), 4),
        ("the torus", &ring, wall(0.21, 0.99), 4),
    ];
    for (name, partner, wall, arcs) in kinds {
        for by in [0.0, 0.7, 2.1] {
            let partner = partner(by);
            let read = built(&partner, &wall)
                .unwrap_or_else(|e| panic!("{name} turned {by} is read: {e:?}"));
            assert_eq!(read.nodes().len(), 1, "{name} turned {by}: one node");
            let carried = read
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("{name} turned {by} carries: {e:?}"));
            assert_eq!(
                carried.components().len(),
                arcs,
                "{name} turned {by}: its arcs"
            );
            for (k, arc) in carried.components().iter().enumerate() {
                let rest = chord_at_rest(&arc.carrier, arc.span, (&partner, &wall), 0.2);
                assert!(
                    rest.is_ok(),
                    "{name} turned {by}: arc {k} certifies at rest: {:?}",
                    rest.err()
                );
            }
        }
    }
}

/// **A node pair carries however it is turned**: a wall nearly osculating
/// a sphere, a cylinder and a torus, and a saddle cut by a plane, each at
/// rest and turned by 0.7 about `(1, 2, 3)`, by 2.1 about `(3, −1, 2)` and
/// by 0.3 about `z`, is read with its one node and carried to it,
/// and every chord certifies at rest. Each turn of the first three is a row,
/// since one takes minutes at the least ε. The saddle turned by 0.7 is a row
/// of its own ([`a_saddles_node_carries_turned_by_0_7`]).
///
/// Red against the box an arc's end is read in at its node taken along the
/// world's axes: every turned pair then names no ray. And at the least ε,
/// on the sphere turned by 0.3, against a crossing marched from where it
/// settles alone.
#[test]
fn a_spheres_node_carries_at_rest() {
    node_carries("the sphere", [0.0]);
}

/// [`a_spheres_node_carries_at_rest`], of the sphere turned by 0.7.
#[test]
fn a_spheres_node_carries_turned_by_0_7() {
    node_carries("the sphere", [0.7]);
}

/// [`a_spheres_node_carries_at_rest`], of the sphere turned by 2.1.
#[test]
fn a_spheres_node_carries_turned_by_2_1() {
    node_carries("the sphere", [2.1]);
}

/// [`a_spheres_node_carries_at_rest`], of the sphere turned by 0.3.
#[test]
fn a_spheres_node_carries_turned_by_0_3() {
    node_carries("the sphere", [0.3]);
}

/// [`a_spheres_node_carries_at_rest`], of the cylinder.
#[test]
fn a_cylinders_node_carries_at_rest() {
    node_carries("the cylinder", [0.0]);
}

/// [`a_spheres_node_carries_at_rest`], of the cylinder turned by 0.7.
#[test]
fn a_cylinders_node_carries_turned_by_0_7() {
    node_carries("the cylinder", [0.7]);
}

/// [`a_spheres_node_carries_at_rest`], of the cylinder turned by 2.1.
#[test]
fn a_cylinders_node_carries_turned_by_2_1() {
    node_carries("the cylinder", [2.1]);
}

/// [`a_spheres_node_carries_at_rest`], of the cylinder turned by 0.3.
#[test]
fn a_cylinders_node_carries_turned_by_0_3() {
    node_carries("the cylinder", [0.3]);
}

/// [`a_spheres_node_carries_at_rest`], of the torus.
#[test]
fn a_toruss_node_carries_at_rest() {
    node_carries("the torus", [0.0]);
}

/// [`a_spheres_node_carries_at_rest`], of the torus turned by 0.7.
#[test]
fn a_toruss_node_carries_turned_by_0_7() {
    node_carries("the torus", [0.7]);
}

/// [`a_spheres_node_carries_at_rest`], of the torus turned by 2.1.
#[test]
fn a_toruss_node_carries_turned_by_2_1() {
    node_carries("the torus", [2.1]);
}

/// [`a_spheres_node_carries_at_rest`], of the torus turned by 0.3.
#[test]
fn a_toruss_node_carries_turned_by_0_3() {
    node_carries("the torus", [0.3]);
}

/// [`a_spheres_node_carries_at_rest`], of the saddle's plane.
#[test]
fn a_saddles_node_carries_however_it_is_turned() {
    node_carries("the plane", [0.0, 2.1, 0.3]);
}

/// [`a_spheres_node_carries_at_rest`], of the saddle's plane
/// turned by 0.7. Pinned red at the default ε since ONEROUND's PR 11815. It
/// is not run at the least ε, where it had not answered in 110 minutes
/// (`work/sectarms/a-node-arcs-certificate-multiplies-its-ladders-and-gives-no-answer-in-two-hours.md`).
/// The pin's row is
/// `work/oneround/a-node-pair-turned-refuses-at-the-default-eps-since-pr-11815-and-at-the-least-since-pr-11605.md`.
#[test]
fn a_saddles_node_carries_turned_by_0_7() {
    let eps = Tol::witness().eps();
    if eps == test_utils::least_eps() {
        return;
    }
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a saddle's node carries turned by 0.7",
        &["the plane turned 0.7", "no rung proved one arc"],
        || node_carries("the plane", [0.7]),
    );
}

/// The pair of `partner` turned by each of `angles`, read and carried
/// ([`a_spheres_node_carries_at_rest`]).
fn node_carries<const N: usize>(which: &str, angles: [f64; N]) {
    if Tol::witness().eps() >= 1e-7 {
        // The arcs cross within the band
        // ([`a_nearly_osculating_node_is_carried_to_and_certified_at_rest`]).
        return;
    }
    let one = geom::Radius::fixture(1.0, Tol::witness());
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let wall = |a: f64, b: f64| separable(&[0.0, 0.0, a], (-0.1, 0.2), &[0.0, 0.0, b], (-0.1, 0.2));
    let kinds = [
        (
            "the sphere",
            Surface::Sphere {
                frame: geom::Frame::new(pt(0.0, 0.0, 1.0), z, x),
                radius: one,
            },
            wall(0.505, 0.495),
        ),
        (
            "the cylinder",
            Surface::Cylinder {
                frame: geom::Frame::new(pt(0.0, 0.0, 1.0), y, x),
                radius: one,
            },
            wall(0.505, -0.005),
        ),
        (
            "the torus",
            Surface::Torus {
                frame: geom::Frame::new(pt(0.0, 0.0, 2.5), y, x),
                ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
            },
            wall(0.21, 0.99),
        ),
        ("the plane", level(0.0), wall(1.0, -1.0)),
    ];
    let turns = [
        (z, 0.0),
        (Vec3::new(1.0, 2.0, 3.0), 0.7),
        (Vec3::new(3.0, -1.0, 2.0), 2.1),
        (z, 0.3),
    ];
    let kinds: Vec<_> = kinds.iter().filter(|(name, ..)| *name == which).collect();
    assert_eq!(kinds.len(), 1, "{which}");
    for (name, partner, wall) in kinds {
        for by in angles {
            let (axis, _) = turns.into_iter().find(|t| t.1 == by).unwrap();
            let turn =
                geom_core::Affine3::rotation_about_axis(pt(0.0, 0.0, 0.0), axis.normalize(), by);
            let mut partner = partner.clone();
            match &mut partner {
                Surface::Sphere { frame, .. }
                | Surface::Cylinder { frame, .. }
                | Surface::Torus { frame, .. }
                | Surface::Plane { frame } => {
                    *frame = geom::Frame::new(
                        turn.transform_point(frame.origin()),
                        turn.linear * frame.axis(),
                        turn.linear * frame.u_ref(),
                    );
                }
                _ => unreachable!("no other partner here"),
            }
            let Surface::Nurbs(net) = wall else {
                unreachable!("a wall is a net")
            };
            let wall = Surface::Nurbs(std::sync::Arc::new(
                net.map_points(|p| turn.transform_point(p)),
            ));
            let at = format!("{name} turned {by} about {axis:?}");
            let read = built(&partner, &wall).unwrap_or_else(|e| panic!("{at} is read: {e:?}"));
            assert_eq!(read.nodes().len(), 1, "{at}: one node");
            let carried = read
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("{at} carries: {e:?}"));
            assert_eq!(carried.components().len(), 4, "{at}: four arcs");
            for (k, arc) in carried.components().iter().enumerate() {
                let rest = chord_at_rest(&arc.carrier, arc.span, (&partner, &wall), 0.2);
                assert!(rest.is_ok(), "{at}: arc {k} at rest: {:?}", rest.err());
            }
        }
    }
}

/// The nearly osculating pair on a wall cut a millimetre from the node, at
/// the size where the run's ε is `share` of the ball's radius, read; with
/// the windows whose margin was read and the arcs whose certificate was
/// asked. Over the ball's radius the wall's `x` is in `[−0.001, 0.199]`.
/// Two arcs run from the node to that side, and the other two close into
/// one loop, five hundred samples long, from the node back to it.
#[allow(clippy::type_complexity)]
fn beside_a_side(
    share: f64,
) -> (
    Result<PairSection<f64>, SectionError>,
    (Surface<f64>, Surface<f64>, f64),
    (usize, usize),
) {
    let r = band().zero() / share;
    let wall = separable(
        &[0.0, 0.0, 0.505 / r],
        (-0.001 * r, 0.2 * r),
        &[0.0, 0.0, 0.495 / r],
        (-0.1 * r, 0.2 * r),
    );
    let ball = Surface::Sphere {
        frame: geom::Frame::new(pt(0.0, 0.0, r), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, Tol::witness()),
    };
    let counts = [
        &crate::ssi::enclose::CHART_MARGINS,
        &crate::ssi::enclose::ARCS_CERTIFIED,
    ];
    for count in counts {
        count.with(|n| n.set(0));
    }
    let read = built(&ball, &wall);
    let [windows, arcs] = counts.map(|c| c.with(core::cell::Cell::get));
    (read, (ball, wall, r), (windows, arcs))
}

/// `carrier` over `span` is the whole lobe on `x > 0` of the figure eight
/// [`beside_a_side`]'s ball (radius `r`) and wall meet in: each sample
/// within ε of both, and the farthest at the lobe's tip, where `y` is
/// zero, at `z = r/50.5`.
fn is_the_figures_lobe(carrier: &geom::Curve3<f64>, (t0, t1): (f64, f64), r: f64) {
    let eps = band().zero();
    let mut far = 0.0_f64;
    for k in 0..=4000 {
        let q = carrier.eval(t0 + (t1 - t0) * f64::from(k) / 4000.0);
        let on_ball = (q.distance(pt(0.0, 0.0, r)) - r).abs();
        let on_wall = (q.z - (0.505 * q.x * q.x + 0.495 * q.y * q.y) / r).abs();
        assert!(on_ball <= eps && on_wall <= eps, "off the pair at {q:?}");
        far = far.max(q.x / r);
    }
    let z = 1.0_f64 / 50.5;
    let tip = (z + 49.5 * z * z).sqrt();
    assert!(
        (far - tip).abs() <= 1e-6,
        "the lobe's tip: {far}, not {tip}"
    );
}

/// **A node nearer a side than its arcs' end spans is read, and its loop
/// carried back to it** ([`beside_a_side`]): no box about the node that
/// holds the loop's whole end span fits inside the wall, and the pair is
/// read all the same. The loop certifies at rest.
///
/// Red against a rung read past the first window that straddles: the
/// bound is on the windows whose margin is read, at most 325 over these
/// shares, and such a rung reads at least 408 at each. Red
/// where ε is 1e-10 of it against `φ` at a point read in intervals alone:
/// the loop's start is then not placed.
///
/// The answer is the closed form's ([`is_the_figures_lobe`]): over the
/// ball's radius the locus is `x² = z + 49.5z²`, `y² = z − 50.5z²`, a
/// figure eight about the node. Its lobe on `x > 0` lies whole inside the
/// wall, and the side cuts the other in two arcs.
#[test]
fn a_nearly_osculating_node_against_a_side_is_carried_to() {
    for share in [1e-7, 1e-8, 1e-9, 5e-10, 3e-10, 1e-10] {
        // The wall reaches a fifth of the radius out, and the session's box
        // a kilometre.
        if 0.2 * band().zero() / share > 1e3 {
            continue;
        }
        let (read, (ball, wall, r), (windows, _)) = beside_a_side(share);
        let read = read.unwrap_or_else(|e| panic!("at {share:e} the pair is read: {e:?}"));
        let [node] = read.nodes() else {
            panic!("at {share:e} one node: {:?}", read.nodes());
        };
        let off = 1e-11 * r;
        assert!(node.point.distance(pt(0.0, 0.0, 0.0)) <= off, "{node:?}");
        let carried = read
            .carry(Some(SsiLane::marched()), band())
            .unwrap_or_else(|e| panic!("at {share:e} it carries: {e:?}"));
        carried_to("the node by the side", &carried, node.point, off);
        let (loops, sides): (Vec<_>, Vec<_>) = carried
            .components()
            .iter()
            .partition(|c| c.shape.nodes() == [Some(0), Some(0)]);
        let ([loop_], [_, _]) = (&loops[..], &sides[..]) else {
            panic!("at {share:e}: {} loops, {} arcs", loops.len(), sides.len());
        };
        let rest = chord_at_rest(&loop_.carrier, loop_.span, (&ball, &wall), 0.2 * r);
        assert!(rest.is_ok(), "at {share:e} the loop: {:?}", rest.err());
        is_the_figures_lobe(&loop_.carrier, loop_.span, r);
        for arc in sides {
            let (t0, t1) = arc.span;
            let tip = if arc.shape.nodes()[0].is_some() {
                t1
            } else {
                t0
            };
            let tip = arc.carrier.eval(tip);
            assert!(
                (tip.x + 0.001 * r).abs() <= off,
                "at {share:e} an arc ends on the side: {tip:?}"
            );
        }
        assert!(windows <= 360, "at {share:e} {windows} windows were read");
    }
}

/// **The same node on a smaller ball refuses typed at a bounded cost**
/// ([`beside_a_side`]). Where ε is 1e-6 of the ball's radius two crossings
/// of the side are within the band of each other.
/// No arc is asked its certificate, and at most 560 windows are read.
#[test]
fn a_nearly_osculating_node_against_a_side_refuses_at_a_bounded_cost() {
    let (read, _, (windows, arcs)) = beside_a_side(1e-6);
    assert!(
        matches!(&read, Err(SectionError::Pinched { predicate })
            if *predicate == crate::BoundaryRead::Crossing.erased()),
        "{read:?}"
    );
    assert_eq!(arcs, 0, "{arcs} arcs were asked");
    assert!(windows <= 1_000, "{windows} windows were read");
}

/// **A lemniscate a hundredth of a unit across is listed and carried**:
/// its node's two loops each carried to it at both ends. Red against the
/// node's fine pad reaching past `ssi::certify::NODE_PAD_REACH` of one
/// node-box half (sixteen): its tube narrows across most of the wall,
/// and the reading's accounting runs out of cells.
#[test]
fn a_lemniscate_a_hundredth_across_is_listed_and_carried() {
    let s = 0.01;
    let built = built(&level(0.0), &scaled_lemniscate(s)).unwrap();
    let carried = built.carry(Some(SsiLane::marched()), band()).unwrap();
    assert_eq!(carried.components().len(), 2, "two loops");
    carried_to("the lemniscate", &carried, pt(0.0, 0.0, 0.0), 1e-11);
}

/// **A node's box is its settle reach** (C2's node end): on the cross
/// saddle `z = 4XY` (`φ`'s Hessian of norm 4 in metres per metre²) each
/// arc's node box reaches between 6 and 12 times `√ε` (the band's zero)
/// from the node, at every ε the suite runs: the march's settled
/// samples stop where `|∇φ|·d` falls to `ssi::ends::NODE_SETTLE_FLOOR`
/// tolerances, `d ≤ 4√ε`, and the box is `ssi::certify::NODE_BOX_REACH`
/// of the last one's reach.
///
/// Red against: the settle floor at 4 (the box at about 2√ε) or 4096
/// (the end span past the node's reach, no node read), the settles at 4
/// (the box at the march's entry, about 60√ε), and the box's reach
/// halved or doubled.
#[test]
fn a_node_box_is_its_settle_reach() {
    let s = built(&level(0.0), &cross()).unwrap();
    let carried = s.carry(Some(SsiLane::marched()), band()).unwrap();
    for (k, c) in carried.components().iter().enumerate() {
        let b = c
            .boxes
            .iter()
            .find(|b| b.node.is_some())
            .expect("a node box");
        let half = 0.5 * (b.hi[0] - b.lo[0]).max(b.hi[1] - b.lo[1]);
        let ratio = half / band().zero().sqrt();
        assert!(
            (6.0..=12.0).contains(&ratio),
            "arc {k}'s node box reaches {ratio}√ε"
        );
    }
}

/// **The node reading decides a node and nothing else** (C5, C2's node
/// end; [`crate::ssi::node::decide`]): over a box about the cross's
/// centre it reads a node; with the plane a hundred band escalations off
/// the node's level the saddle point's value is past the band, and with
/// it half the band off, within it, the reading a node; over the bowl's top a touch; and
/// over a box a micron from the node holding no critical point, or one
/// whose edge holds the node, where the operator never proves the zero
/// alone, nothing.
///
/// Red against: the Hessian's determinant's sign dropped (the bowl reads
/// a node), the value's decision dropped (the plane off its level reads a
/// node), and the Krawczyk proof dropped (the box with the node on its
/// edge reads a node).
#[test]
fn the_node_reading_decides_a_node_and_nothing_else() {
    use crate::ssi::enclose::NurbsBoxes;
    use crate::ssi::exhaust::UvRect;
    use crate::ssi::node::{Kind, decide};
    use crate::ssi::residual::ImplicitForm;
    let about = |c: (f64, f64), h: f64| UvRect {
        u: (c.0 - h, c.0 + h),
        v: (c.1 - h, c.1 + h),
    };
    let bowl = separable(
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
        &[-0.5, 2.0, -2.0],
        (0.0, 1.0),
    );
    let off = (0.500_02, 0.499_97);
    type Case = (&'static str, Surface<f64>, f64, UvRect, Option<Kind>);
    let cases: [Case; 6] = [
        ("the node", cross(), 0.0, about(off, 1e-4), Some(Kind::Node)),
        (
            "a hundred escalations off its level",
            cross(),
            100.0 * band().escalate(),
            about(off, 1e-4),
            None,
        ),
        (
            "within the band of its level",
            cross(),
            0.5 * band().zero(),
            about(off, 1e-4),
            Some(Kind::Node),
        ),
        (
            "the bowl's top",
            bowl,
            0.0,
            about(off, 1e-4),
            Some(Kind::Touch),
        ),
        (
            "no critical point",
            cross(),
            0.0,
            about((0.5 + 1e-6, 0.5), 2e-7),
            None,
        ),
        (
            "the node on the box's edge, never proved alone",
            cross(),
            0.0,
            UvRect {
                u: (0.5, 0.5002),
                v: (0.4999, 0.5001),
            },
            None,
        ),
    ];
    for (what, wall, h, rect, want) in cases {
        let Surface::Nurbs(net) = &wall else {
            panic!("a spline wall")
        };
        let jets = NurbsBoxes::new(net);
        let form = ImplicitForm::of(&level(h)).expect("a plane");
        let got = decide(&jets, &form, rect, band()).map(|d| d.kind);
        assert_eq!(got, want, "{what}");
    }
}

/// A hand-built branch over the flat wall `S(u, v) = (u, v, 0)`: its
/// chart chain along `v = ½` through `pts` (degree 1, on `knots`'s
/// interior), the carrier `carrier`, and the node box `node` at its end.
fn hand_built(
    pts: &[(f64, f64)],
    inner: &[f64],
    carrier: geom::NurbsCurve3<f64>,
    node: [Option<(f64, f64)>; 2],
) -> crate::ssi::SsiBranch {
    use crate::ssi::SsiTube;
    use crate::ssi::certify::SsiCertificate;
    use geom::NurbsCurve2;
    use geom_core::Point2;
    let mut k = vec![0.0, 0.0];
    k.extend_from_slice(inner);
    k.extend([1.0, 1.0]);
    let pcurve = NurbsCurve2::new(
        KnotVector::clamped(k, 1).unwrap(),
        pts.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
        vec![1.0; pts.len()],
    )
    .unwrap();
    crate::ssi::SsiBranch::stand_in(
        carrier,
        pcurve,
        SsiCertificate {
            samples: 0,
            on_locus_max: 0.0,
            hull_sup: 0.0,
            tube: SsiTube::Chart {
                rung: 0.01,
                pad_u: 0.01,
                pad_v: 0.01,
                nodes: node,
                layout: crate::ssi::ChartLayout::Runs,
            },
            tube_transversality: 1.0,
            tube_boxes: 3,
        },
        0.7,
    )
}

/// The flat wall `S(u, v) = (u, v, 0)` and the node at its centre on
/// the chart's axes.
fn flat() -> (NurbsSurface<f64>, SectionNode<f64>) {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = NurbsSurface::new(
        k.clone(),
        k,
        vec![
            pt(0.0, 0.0, 0.0),
            pt(0.0, 1.0, 0.0),
            pt(1.0, 0.0, 0.0),
            pt(1.0, 1.0, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    let node = SectionNode {
        point: pt(0.5, 0.5, 0.0),
        normal: Vec3::unit_z(),
        lines: [Vec3::unit_x(), Vec3::unit_y()],
        above: Some(PairSide::First),
    };
    (net, node)
}

/// **An end's ray is its last box's sector, and its tangent must agree**
/// (C5; `ray_at`): a chain along `v = ½` from `u = 0.9` into the node's
/// box, its last box before it in the `+x` ray's sector. A carrier
/// coming in along `+x` names that ray; one whose end tangent leaves the
/// node along `+y` though its tube lies along `+x` refuses
/// `NurbsSectionRead::NodeRay`; and a chain of two windows, both node boxes, holds
/// no box of its own to read a sector from, and refuses as unread.
///
/// Red against: the end tangent's check dropped (the hooked carrier
/// names `+x`), and the window before the node's box read though it is
/// itself a node's (a two-box chain reads a sector off a node's box and
/// refuses as a ray, `NurbsSectionRead::NodeRay`).
#[test]
fn an_ends_ray_is_its_last_boxs_sector_and_its_tangent_agrees() {
    use geom::NurbsCurve3;
    let (net, node) = flat();
    let extent = geom_core::test_support::fixture_lever(geom_core::Interval::from_certified(1.0));
    let k = |p: usize| {
        let mut v = vec![0.0; p + 1];
        v.extend(vec![1.0; p + 1]);
        KnotVector::clamped(v, p).unwrap()
    };
    let chain = [(0.9, 0.5), (0.6, 0.5), (0.52, 0.5), (0.5, 0.5)];
    let inner = [1.0 / 3.0, 2.0 / 3.0];
    let straight = NurbsCurve3::new(
        k(1),
        vec![pt(0.9, 0.5, 0.0), pt(0.5, 0.5, 0.0)],
        vec![1.0; 2],
    )
    .unwrap();
    let hooked = NurbsCurve3::new(
        k(2),
        vec![pt(0.9, 0.5, 0.0), pt(0.5, 0.6, 0.0), pt(0.5, 0.5, 0.0)],
        vec![1.0; 3],
    )
    .unwrap();
    let box_at_end = [None, Some((0.04, 0.04))];
    let agree = super::ray_at(
        &hand_built(&chain, &inner, straight.clone(), box_at_end),
        &net,
        (1, &node),
        extent,
        band(),
    );
    assert_eq!(agree, Ok(0), "a carrier along +x names +x");
    let differ = super::ray_at(
        &hand_built(&chain, &inner, hooked, box_at_end),
        &net,
        (1, &node),
        extent,
        band(),
    );
    assert_eq!(
        differ,
        Err(SectionError::Pinched {
            predicate: NurbsSectionRead::NodeRay.erased()
        }),
        "a tangent leaving along +y with its tube along +x"
    );
    let both = super::ray_at(
        &hand_built(
            &[(0.5, 0.5), (0.52, 0.5), (0.5, 0.5)],
            &[0.5],
            straight,
            [Some((0.04, 0.04)), Some((0.04, 0.04))],
        ),
        &net,
        (1, &node),
        extent,
        band(),
    );
    assert!(
        matches!(both, Err(SectionError::Unaccounted { .. })),
        "two node boxes and no box between: {both:?}"
    );
}

/// **A witness is read in an arc's own window, never the node's box**
/// (`witness`): on the cross saddle, a chain along `v = ½` into the
/// node's box whose middle parameter falls in that box has no witness; the node's box holds the
/// node's four arcs, where a bracket could land on another.
///
/// Red against: the node's box read as the witness's window.
#[test]
fn a_witness_is_read_in_an_arcs_own_window() {
    use geom::NurbsCurve3;
    let wall = cross();
    let Surface::Nurbs(net) = &wall else {
        panic!("a spline wall")
    };
    let k1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let carrier =
        NurbsCurve3::new(k1, vec![pt(0.9, 0.5, 0.0), pt(0.5, 0.5, 0.0)], vec![1.0; 2]).unwrap();
    // The node's span holds the middle parameter.
    let b = hand_built(
        &[(0.9, 0.5), (0.6, 0.5), (0.5, 0.5)],
        &[0.25],
        carrier,
        [None, Some((0.2, 0.2))],
    );
    let plane = level(0.0);
    let form = crate::ssi::residual::ImplicitForm::of(&plane).unwrap();
    if let Err(why) = crate::ssi::certify::chart_proves(&b, net, &form, band()) {
        panic!("the chart probe proves the hand-built tube at its pads: {why:?}");
    }
    let got = super::witness(
        &b,
        (net, crate::ssi::pose::Anchor::WORLD),
        super::Bracketed {
            surface: &plane,
            form: &form,
        },
    );
    assert!(got.is_none(), "no witness in the node's box: {got:?}");
}

/// **Two arcs of one node are held apart outside its box**
/// (`cells::stand`): two arcs leaving a node at the origin along `+x`
/// and nearly along it. Cells that meet inside the node's box stand at
/// the node; cells that meet again 0.9 from it meet, as two arcs sharing
/// no node do; and cells past the reach stand apart.
///
/// Red against: every pair of cells of two arcs sharing a node read as
/// at the node (the far meeting carried, where a site there reads on
/// both and escalates as if at the node).
#[test]
fn two_arcs_of_one_node_are_held_apart_outside_its_box() {
    use crate::pair_section::cells::{Stand, stand};
    use crate::ssi::enclose::Box3;
    use geom_core::Interval;
    let cell = |lo: [f64; 3], hi: [f64; 3]| Box3 {
        x: Interval::from_bounds(lo[0], hi[0]),
        y: Interval::from_bounds(lo[1], hi[1]),
        z: Interval::from_bounds(lo[2], hi[2]),
    };
    let node = [cell([-1e-3; 3], [1e-3; 3])];
    let reach = band().escalate();
    let near = |dy: f64| cell([5e-4, -2e-4 + dy, -1e-4], [0.5, 2e-4 + dy, 1e-4]);
    let far = |dy: f64| cell([0.5, -1e-4 + dy, -1e-4], [1.0, 1e-4 + dy, 1e-4]);
    assert_eq!(
        stand(near(0.0), near(0.0), &node, reach),
        Stand::AtNode,
        "cells reaching into their node's box stand at the node"
    );
    assert_eq!(
        stand(far(0.0), far(0.0), &node, reach),
        Stand::Meet(0.0),
        "cells meeting 0.9 from their node meet"
    );
    assert_eq!(
        stand(far(0.0), far(0.0), &[], reach),
        Stand::Meet(0.0),
        "as two arcs sharing no node do"
    );
    assert_eq!(
        stand(far(0.0), far(0.01), &node, reach),
        Stand::Apart,
        "cells past the reach stand apart"
    );
}
