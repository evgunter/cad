# PR 12341, full review at `dd7ce927d69`

**APPROVE.** No false certificate in 756 tries to get one (and in 420 more without the seat), and the second reading
is sound by reading. One MINOR on a doc that is no longer true, one on a missing row.

## Can the second reading prove what is not so?

**By reading: no.** The axes of `Seat` enclose one orthonormal frame, so each surface's
origin and axes, and each control point, are enclosures of what they were in a rigid map of
the world. `Frame::new` squares the two turned axes again in intervals, which still holds the
true frame, since the true axes are square. The radii, the band, the widest rung and the
extent are lengths, which the map keeps. The ends are read off the seated net over its whole
domain, which is what the first reading does for a spline. Every reader of a tube's region
that I found (`counted_chain`, `narrow_rung`, `wider_chain`) reads a march's, which has a slab
and never this frame; an edge's certificate keeps no region (`Prover::Door`).

**Demonstrated.** `probe.patch` has two rows:

- *The frame holds the pair*: 3,000 random pairs of plane, cylinder, sphere, torus and cone,
  up to 2 km from the origin, with a random cubic. At 78,000 places each surface's equation,
  the gradients' lengths and the angle between them read alike in the world and in the frame.
- *What must refuse, does*: seams of two arc rims crossing at 0.3 down to 0.003 rad, at random
  turns, tips and places up to 40 m off. Seven false carriers each, every one on both surfaces to
  within ε/2: through the node (short, long, crowded there), and starting 3 or 30 ε before or
  after it.

| ε | false carriers certified | seams certified | arcs clear of the node |
|---|---|---|---|
| 1e-9 | **0 of 420** | 60 of 60 | 60 of 60 |
| 1e-9, the seat switched off | 0 of 420 | 34 of 60 | 53 of 60 |
| 1e-6 | **0 of 168** | 16 of 24 | 20 of 24 |
| 2e-12 | **0 of 168** | 14 of 24 | 24 of 24 |

So at 1e-9 the claim "at every turn down to 0.0031" holds in my draw too. Both orders of the
operands agree everywhere.

## Findings

1. **MINOR, by reading (sure). The certificate now names a region that it did not prove.**
   `SsiTube::Spatial`'s doc says that the region recorded must be the one proved, and
   that it is the carrier's cover padded by `radius`, with cubes at the nodes. For a seated edge
   those boxes and cubes lie in the pair's own frame, and nothing in the certificate says so.
   `certify_rung3` is public and hands it out. No reader rebuilds an edge's tube today; one
   that does would bank boxes along the world's axes that nobody proved. A sentence there, or
   a mark on the tube.
2. **MINOR (sure). No row holds the frame itself**, as you say. The first row of the probe does:
   take it if it is of use. It costs 1.5 s at 3,000 pairs; 200 would do.

## Hosted

Two jobs are red, by one row each, and both rows are main's, filed in
`main-red-closure-yml-is-red-after-pr-12328-merged`: `the_level_tilt_reads_the_nearer_span_from_above`
and `a_curved_bound_is_levered_at_its_reach_from_the_vertex`. Lint, the slow set and the rest
are green. `test (kernel)` stopped at that row in `geom-brep`'s set, and passed 8,603 of 8,604 in
the longest run it lists.

## Not run

The turned bodies, by me (the slow set ran them green). The cost. Cones and cylinders in the
seam rows. Scalars other than `f64`. Seams near tangent at both ends.

## Style

- Q2 (sure): the `expect` on `Frame::new` in `pose::seated` says that "nothing is squared".
  The door squares; it is sound because the enclosures hold the square frame. Say that.
- Q4: finding 1.
- Q7 (likely): trying the world's axes first and the frame after is right for "nothing is
  lost", and costs only where it refused.
- Q1, Q3, Q5, Q6, Q8: nothing. What it does not promise is said beside it, and measured.
