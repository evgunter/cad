# Review: an op joins two pieces that may lie on each other

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL. PR 11129, frozen head `4701258a466205ae3e263d2981561e65b1c6b9a4`, base `c334245e31b91d7015fd6519f30f43780280d866` (PR 11106's `-fixes` branch, which another reviewer has: review only the difference between the two). Row: `work/scalar/an-op-does-not-see-an-operands-unread-contact.md` (P0). Implementer's brief: `briefs/an-op-joins-two-pieces-that-may-lie-on-each-other.md`. The rule is DESIGN `[topology.records]` and `[topology.conventions]`.

## What it does

An operand can hold two solids that lie on each other over an area with no record of it. An op that made one solid of them built the seat in as a crack and returned `Ok`. Now the result gate asks: where a solid of the result holds faces of two solids of one operand (`CameFrom`), each opposed flat pair of them is read by the census's own reading (`census::joined_rest`). A rest refuses `TouchesItself`, and a pair not read `JoinedRestUnread`.

**Known and not a finding**: a curved seat still builds its crack. It is a P0 row of its own, with a lane on it.

## Claims to falsify

1. **No crack along a flat seat comes back as `Ok`.** Look for one: other seats whose area the region door does not read (two arcs, a seat with a hole, a spline edge, a sliver, a seat split over several faces of one carrier), other ops and routes. `∪`, `∩`, `∖` in both orders; n-ary doors; a tool that is cut in, so that the op re-enters; `cut_material`; `split`; a transformed or copied operand; an operand that is itself a result; an imported one. Judge by `validate_pseudomanifold` on what comes back.
2. **Which piece a face came from is right through every rewrite** (`CameFrom::of`): the cut-ins, the join, the output stage's substitutions, the partings, the merge, a re-entry, the fallback paths. A face that is lost here is a pair that is never asked, and that fails silent. Is there a path to a `BooleanBody` that gives the gate an empty or stale `CameFrom` where the operand has two solids? Can a face be merged with one of the *other* operand's and lose a row?
3. **Nothing sound newly refuses.** Two pieces that meet at a point, along a line, or over an area whose record the operand holds and the op dissolves; flat faces on one plane that are near and do not touch; faces that touch at a rim in the band; pieces whose seat the other operand covers or cuts away. Compare verdicts with the base's tree, and say what `JoinedRestUnread` costs.
4. **The question is asked of the *result's* faces.** Can the op have changed a face so that its result pair no longer rests, or reads differently from the operand's, while the crack stays?
5. **`Held::joined` passes over a copy that fails** (`let Ok(Some(..)) = joined_rest(..) else { return Ok(()) }`), on the ground that the finish copies the same body and refuses. Is that so on every route from the gate to a returned body?
6. **At a dual and at `Sym`** the answer is the base's. `AtRestPolicy::at_base` replaced two methods: do the roles and the claims still read what they read, with the same decisions in the log?
7. **An op that joins nothing pays nothing**: one solid in each operand does no search. And what does it cost where each operand has many solids (a pattern of forty pins in one plate)?
8. **The refusal**: is the sentence true in each case that raises it, and does each half of its recourse work? Unite the two bars first, and see. `TouchesItself.record` is `None` now where it was a number: who reads it (Python, the viewer, the refusal tables)?

## Style

`docs/prompts/reviewer-style-lane.md`, by path. In particular the two homes of `CameFrom::of` (three call sites with different arguments), `RestUnread` beside the census's own `UnreadOf`, and the paragraph in `crates/topo/README.md`: does it state only what the code does?

## Runs

The lane is running the fast sets of `topo`, `sweep` and `editor-core` with counts at this head's code. Do not repeat them. Run what bears on the claims: poses of your own, both trees where a verdict could differ (a target directory for each worktree), and mutants of the lineage. Three ε (1e-9, 1e-6, 1.37e-12) for whatever you add.
