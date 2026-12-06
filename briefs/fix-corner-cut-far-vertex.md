# Trace and fix: a corner cut along an edge leaves a half no depth presents (P0)

Row: `work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md` (on main). Read all of it, including EMBEDCORNER's "More witnesses" section.
Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/corner-cut-far-vertex`.

## The failure

Since PR 8309 (`embedchart/grid-on-line`), `clearance::cut_at` through `injective::corner_cut` cuts a cell on a reflex corner's line. That line is the corner's own edge, and the edge runs to a far vertex the cell also holds. The half beyond the cut is then `Local` at every depth, and the pair splits to the depth floor.

Three witnesses, all valid bodies, now refused:
- **The revolved notch.** It lives on EMBED's unmerged `embed/near-run` at `c96eff0be2`; the row gives the reproduction. EMBED excepts its control row by name until this lands.
- **`a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring`**: 2 asks.
- **`parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`**: 6 asks.
The cut's gain is `a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings` (8 asks Refused → Embedded). Keep it.

EMBEDCORNER's PR 8433 (merged) fixed a sibling, the brick: `quadrant` mirrors R across the line (`past_line`). It does not read the notch.

## Step 1: trace, and choose the fix's place

Candidates, not a ruling:
- (a) `cut_at`/`corner_cut` does not cut on a corner line whose edge's far vertex lies strictly inside the cell (or cuts so the far vertex is not on the common side).
- (b) The presentation reads a half that holds an edge along its side with a vertex at the side's corner.
- (c) The two census bodies may be the sibling row `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner` (P2), reached via the cut. Check whether `corner_cut`'s `wrap` moves the line off its stored value.

Also answer the row's open question: why does the planar notch hold?
- If the choice between (a) and (b) is a real design fork (both sound, different reach), report the trace and both options before implementing; I will run designers.
- If one is clearly right, proceed.

## Step 2: fix

- Sound, and no new ε.
- Pin the three witnesses. Port the notch body as a topo row, or an equivalent sweep row, if `embed/near-run` is not on main.
- Add a unit row for the mechanism.
- Keep the 8-ask gain.
- Run EMBED's census door before and after (the comparison in the row) and post the per-test ask diffs.

`clearance.rs` is EMBEDWALK's: log any change to `cut_at` in `work/embedwalk/log.md`. `injective.rs` is shared.

Open a PR, but do not merge it. Report via send_message to "@parent".
