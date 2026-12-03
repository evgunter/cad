# EMBEDCHART — trace: the nodes union at Interval holds, mirrored, since past-corner

You are a **trace lane**. Row (P0, main red):
`work/green/main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner.md`
(filed by PR 8129; on that branch until it lands — read it with
`git show origin/embedchart/both-shared:<path>`).

`sweep::all self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_refuses`
(slow set) is red on main since EMBEDCORNER's PR 8075
(`embedcorner/past-corner`, merged at `94dde70c9`): "on the grid, ∪,
mirrored across a generic plane at Interval: refuses off the nodes:
Holds". The row pinned that leg refusing (`Budget` or
`Uncertified { Departure }`) off the nodes, per
`work/embedchart/a-crosss-cap-and-wall-refuse-across-their-rim-at-interval.md`.

**The question: is the new `Holds` a true certificate?**

1. Reproduce on `origin/main`. Name the pair that now holds, the cells
   where it used to refuse, and the reading that now certifies them
   (which arm of 8075's change, `present_*`, separator, signs).
2. Decide whether that reading is sound for this body: argue it, and
   check it against an independent oracle (sample the two faces densely
   near the rim in the mirrored pose at the failing scalar; a crossing
   or a contact within the band near the certified cells is a false
   certificate).
3. Check the other legs: why only mirrored, only ∪, only Interval?
   If the same reading certifies the unmirrored legs at f64, say why
   the mirrored Interval leg was the last to turn.

**Then:**
- If sound: re-pin the leg to `Holds` with a comment naming the reading,
  close the green row, and say whether
  `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval` closes
  (close it if every one of its witnesses now holds; otherwise record
  what is left). PR titled `embedchart/nodes-union-repin: …`.
- If unsound or undecided: do NOT re-pin. Report at once to the
  orchestrator with the failing cell and the reading, and file the
  defect on EMBEDCORNER (the reading's owner) with `file:line`. Your PR
  then carries only the row and the evidence.

Read `docs/prompts/implementer-discipline.md` (binding) and `CLAUDE.md`
first. Mechanics as in `briefs/trace-then-fix-common.md` (dev profile at
opt-level 1; foreground rule; no Co-Authored-By trailer; do not merge;
push often). Report ≤80 lines: the pair, the reading, the soundness
argument and oracle result, what you changed, CI state.
