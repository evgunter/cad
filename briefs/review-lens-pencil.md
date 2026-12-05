# EMBEDCHART — review: lens-pencil

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8236, branch `embedchart/lens-pencil`.
- **Frozen head**: `1837d86ada5908ca08ebc9f4374cc95706245d30` (main
  `58029dc4b8` merged in, with 8129, 8138, 8152; if the branch moved,
  review the head you fetched and say so).
- **Implementer brief**: `briefs/lens-pencil.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order.md`
  (read "Decided (Ev, PR 8077, 2026-12-03)").
- **Design notes**: `origin/analysis/design-fork/node-lens`
  (`round2-A.md`, `round2-B.md`).
- **Probe branch**: `embedchart/lens-pencil-review-<your letter>`.

The cylinder node's tangent lens, refused typed `SecondOrder` at depth 0
on main, is now parted by a pencil: on one face the other cylinder's
quadric is μ·P₊·P₋ + R (P± the two shared arcs' planes). R is an exact
quadratic about the node with enclosed coefficients, decided within the
band after dividing by the radius. Each plane's sign is read at first
order on the face presented against that arc alone (the existing
one-arc corner arm). The parting is a sagitta, curvature
2|μ|·sin·sin/3r as a lower bound, which must pass the band at the
pair's extent. Tier 3's turn is checked on each arc. A cell reaching
more than the node's corner, or with a `Local` one-arc presentation,
splits typed `SecondOrder`; otherwise an unread lens refuses at once.
Cylinders only. Census: `SecondOrder` at a node 343 → 14, Embedded
1342 → 1630, no `Crosses` or pinned refusal to `Embedded` (lane's
claim). Tour identical.

**The lane departed from the brief in one place**: the brief said to
read the tie from tier 3 (`Geometric::facts().ties(v)`), but tier 3
keeps no tie at a lens node (it pairs only two *different* edges
leaving along one ray; a lens's faces share both arcs). So the pencil
reads the parting itself, citing DESIGN's "where tier 3 holds no fact,
that reading is the only one", and filed
`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`.

## Claims to falsify

1. **R within the band.** R is enclosed "over a box of any width" as an
   exact quadratic about the node. Check the expansion is exact (no
   dropped term, the right centre), the enclosure sound at `Interval`
   and f64, and the division by the radius conservative. Build a cell
   where R's enclosure is decided small but the true residual is not.
2. **Each plane's sign.** Read off the one-arc presentation at first
   order. Find a cell where that presentation names a side it does not
   hold (the arc's far end in the cell, the second node in the cell, a
   plane nearly tangent to the face).
3. **The sagitta bound.** Is 2|μ|·sin·sin/3r a true lower bound of the
   parting over the pair's extent? Check the "3", the sines' reading
   (enclosed? at which point?), and a lens too short for its sagitta.
4. **The ball and the sliver conceded.** √(band/κ) at the node and a
   sliver along each arc: is that what Ev's ruling (PR 8077 / 8059's
   √(2·band/κ_rel)) concedes, or more?
5. **The near-lens negative.** A carrier moved by ε/4 at three bands:
   is that the right negative? Build a decided crossing near a lens
   (carriers moved so the node is not a tangency) and confirm it never
   certifies.
6. **No tie from tier 3.** Confirm tier 3 really keeps no tie at the
   lens node (read `tied_vertex.rs`), and that the pencil deciding the
   parting itself does not decide anything tier 3 *does* hold
   differently elsewhere (a second spelling of a tied-vertex reading).
7. **The turn check is a cross-check** (its mutant went green). Confirm
   it is not load-bearing, or build the row where it is.
8. **The 288 moves are true.** Sample lens bodies that moved to
   `Embedded`; check embeddedness by an independent oracle. And the 41
   exits newly unmasked: none should be a `Crosses` hidden before.
9. **Couplings**: the hand-built node fixture moved to a crate-root
   test module; `corner_of`'s both-shared case now admits the one-arc
   presentation (on 8129's home?); the split typed `SecondOrder`.

## Design questions the lane raised (weigh; do not decide)

For each, say whether it needs Ev (it changes or reads a ratified
clause in a new way) or is the orchestrator's call, with your
reasoning:
- **Q1.** Ev's ruling reads the lens as a tied vertex and the brief said
  to read the tie from tier 3; tier 3 has none. Should tier 3 keep the
  lens as a fact of the vertex, or is the pencil reading the parting
  itself within the ruling?
- **Q2.** The new sentence in `parts`' doc says a carrier moved by ε is
  not covered. Does that read `[topology.tiers]`' "known to ε" in a new
  way? (Check with `git log -S` what that clause says and who ratified
  it.)

## Siblings and main

- Live on `injective.rs`: `embedchart/reflex-present` (presentation of
  a cell at a reflex corner) and `embedchart/extent-sliver` (PR 8266,
  `clearance::extent_of`). Note conflicts if you test-merge.
- Main's reds, out of scope: `a_flush_union_at_the_session_boxs_wall_holds`
  at 1e-12 (censusread), `a_rod_less_a_tilted_slab_holds_across_its_curved_corners`
  and `the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`
  (filed by this PR as
  `work/green/main-red-the-tilted-slab-corner-count-and-the-crossing-rods-interval-pin.md`;
  confirm they fail on main without the pencil).
