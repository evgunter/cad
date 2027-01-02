---
id: a-spline-crossing-no-path-could-place-reaches-tier-3s-unreachable
kind: issue
title: A spline crossing that blocks every path reaches door_side's unreachable!, so tier 3 would panic
status: closed
opened: 2026-12-24
priority: P2
cost: E
branch: topo/departure-every-kind
closed: 2027-01-02
---

**Closed by PR 11599, which made it reachable from a real body.** At a
tolerance of 1e-6, a block whose edge dips into a cone's wall at a slope of
3e-4 away from the apex: main refuses at the corner, and with that PR the
Boolean built the body and its gate panicked here. `door_side` exempts the
refusal as it does `RegionRayExhausted`: in both, no path to the point
settled, which is a limit and no verdict on the face.

What goes unread there is check 6's question whether the cone's apex lies
inside the sliver's cone face. No other check asks it. In that pose it does
not: the face lies in the block, and the apex is 0.335 from the block's
corner, outside it. The six volumes are right against the geometry.

The reproduction below no longer reaches the refusal, since main reads that
region now. The row is
`one_region::tests::a_point_no_path_to_which_settled_is_unplaced`, which
hands the refusal over.

Found on 2026-12-24 beside `sect/clear-loops-skipped`, by reading, and
**reproduced on 2026-12-25** from regions built by hand (PR 10902's
review): a creased spline hole less than half a millimetre across on a
cylinder of radius 1 m. No real body is known that reaches it. The panic is
older than that PR: with every edge crossed it comes as often.

`one_region::door_side` (`crates/topo/src/one_region.rs`) maps the face
door's refusals. It exempts `RegionRayExhausted`, `EdgeCarrierUnsupported`
and `CorruptFace`, and answers any other with
`unreachable!("the curved doors answer no {other:?}")`. One other does come
through: `region::meetings` blocks a path as `RegionRefusal::CrossingUnread`
where the kernel holds a spline crossing with no reach it can bound, or
where the ring composite meets a limit. `ray_walk::walk` returns that where
no path answers and one is blocked so, since `Evidence` ranks a blocked path
over one in band, `contain::region_placement` carries it, and
`RegionRefusal::of_face` makes it `PointInSolidError::SplineCrossingUnread`.
Tier 3's one-region clause and check 6 both call `door_side`, and check 6
reads a chart singularity there.

A spline edge cleared of a path by its cover is not crossed, and a point
joined to a placed one crosses nothing, so fewer paths are blocked than
were. Neither rules it out.

`a-kept-crossings-reach-leaves-crossing-unread-blocked` (SCALAR) is about
the same refusal's class, and not about this reader of it.

## The reproduction

Beside the rows of `crates/topo/src/ruled_region_rows.rs`, whose `edge`,
`wall`, `cylinder` and `b` it reads. It panics in `door_side`.

```rust
/// A straight run of `points`, creased at each inner one.
fn creased_run(k: u64, points: Vec<Point3<f64>>) -> Edge<f64> {
    let last = points.len() - 1;
    let mut knots = vec![0.0, 0.0];
    knots.extend((1..last).map(|i| i as f64 / last as f64));
    knots.extend([1.0, 1.0]);
    let kv = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
    let net = geom::NurbsCurve3::new(kv, points, vec![1.0; last + 1]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// A creased hole under half a millimetre across on the unit cylinder, and a point under it that
/// no path reads: `door_side` answers it and does not panic.
#[test]
fn a_crossing_no_path_could_place_is_answered_by_door_side() {
    let at = |y: f64, z: f64| wall(y, z);
    let (top, lo) = (at(0.0, 0.2717), at(0.0, 0.0));
    let left = vec![
        lo,
        at(-1.805e-4, 0.08438),
        at(-2.476e-4, 0.12077),
        at(-2.981e-4, 0.20849),
        top,
    ];
    let right = vec![
        top,
        at(7.3e-5, 0.20636),
        at(1.503e-4, 0.13887),
        at(1.412e-4, 0.07252),
        lo,
    ];
    let region = cylinder(vec![creased_run(1, left), creased_run(2, right)]);
    let mut refused = 0;
    for i in 0..200 {
        let q = wall(-4e-4 + 4e-6 * f64::from(i), -0.1277);
        if matches!(
            region.contains(q, b()),
            Err(RegionRefusal::CrossingUnread { .. })
        ) {
            refused += 1;
            let mut sides = crate::contain::CycleSides::fixture(region.clone());
            let _ = crate::one_region::door_side(&mut sides, q, b());
        }
    }
    assert!(refused > 0, "no point of the scan is refused that way");
}
```

## Done when

`door_side` answers `SplineCrossingUnread` without a panic, by a decision on
which it is: exempt, as a face whose every path was set aside is, or
undecided, as a cycle read in band is. The row above passes.
