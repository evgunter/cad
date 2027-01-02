---
id: a-ball-in-a-cone-escalates-on-a-ring-paths-lean-at-1e-9-and-1e-6
kind: issue
title: A cone with a ball set off its axis escalates on the ring winding's lean at 1e-9 and 1e-6 for two of the ball's poles, and builds at 1e-12
status: open
opened: 2026-12-24
priority: P1
cost: M
---


Found by the review of PR 10060, beside its subject. Run on main at
57c4f8391c and on that PR's 471690098527.

**The pose.** All at `Tol::witness()`, each operand passed through
`sweep::test_support::finished`:

- the cone: `revolved_about_y` of (0, 0), (0.5, 0), (0, 1),
  `Revolution::Full`: base radius 0.5 at y = 0, apex at y = 1;
- the ball: `sweep::test_support::ball_poled(0.45, (0.1, 0.6, 0), pole, tol)`;
- `topo::intersect(cone, ball)` and `topo::subtract(ball, cone)`.

With the pole at +z or -z both refuse at 1e-9 and at 1e-6, and build at
1e-12. With it at +x or (1, 1, 1)/√3 both build at all three.

    Escalated { decision: SelfCheck(RingWinding), diag: Indeterminate { margin:
    3.718606030867413e-9, band: { zero: 1e-9, escalate: 1e-8 },
    predicate: "topo::RingPathRead::Lean" } }

**The margin follows ε**: 3.72e-9 at 1e-9 and 2.04e-6 at 1e-6, positive for
+z and negative for -z, and the same to six digits for the two operations. A
length of the body would not move with ε, so the reading looks at a point
placed by ε, or at a step of that size, and what it finds there can't clear
the band at either. It is typed, with no wrong body, and nothing the caller
can state differently about the shapes cures it.

**Done when** the ring's path is read at a place that the body gives and not
ε, and the two poles build at three ε with the volume the other two give.

## A ball and a rod across its poles do it too (2026-12-26)

Found by `importgate/marched-results`, on main at `2fbbdaef7aa`. The unit ball
poled along z and a rod of radius 0.3 along y, set 0.1 or 0.6 off the centre:
union, subtraction and intersection refuse `SelfCheck(RingWinding)` at 1e-9 and
at 1e-6. With the rod along the poles, 0.1 off, all three build.

## Read 2026-12-26 (nothing run)

Where the path starts is not placed by ε. `read_paths`
(`crates/topo/src/chord_join.rs`) runs paths to the island's point from each of
`outer_references`: the vertices of the face's outer loop, then the midpoints
of its edges. The margin of `CarrierPath::lean` (`ring_path.rs`) is the cosine
between the path's arrival and the chord's left normal, times a lever; the band
enters only as what it is held against. So a margin that follows ε has it from
the stored points, the chord's `travel` or the path's own pieces.
An in-band lean refuses only where no other reference decides
(`climb_agreeing`), and a lean read as zero says nothing (`read`). So here
every other reference's paths were also in band, zero or silent.
Next step: print, for each reference, its point, its paths' leans and the
chord's travel; that says which of the three carries the ε.
