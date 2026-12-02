# EMBEDCORNER — review of PR 8024, reach-preamble (single FULL review)

PR 8024, branch `embedcorner/reach-preamble`, **frozen head
`bc0b84677f`**, base `embed/stuck-typing` (`e8d3e2cd5f`). Unit
`work/embedcorner/the-corner-presentations-each-spell-their-reach-preamble.md`
(on main). Read `docs/prompts/reviewer-style-lane.md` in full: it is the
second half of this review and its output section is owed. Read the PR
body (the change's record) and the diff against its base
(`git diff origin/embed/stuck-typing origin/embedcorner/reach-preamble`).

The diff is a refactor that claims no reading moves. Falsify, each by
execution where you can (a probe, a mutant, a differential run of the
base against the head), and mark each claim HOLDS / FALSIFIED / UNSURE
with the evidence:

1. **No reading moves.** Every replaced expression is the expression it
   replaces on every surface that reaches it. In particular: the PR says
   the corner readers run only on planes, cylinders and tori, so the
   point door (`point_eval`) and the degenerate rectangle door
   (`rect_enclosure`) agree there. Is there any path by which
   `present_line_corner`, `present_vertex_corner`, `present_plane_corner`
   or any site now reading `chart_ball` reaches a spline chart, or a
   point past a knot domain? If yes, what does the head read there that
   the base did not?
2. **The three speeds are one quantity.** `present_plane_corner`'s old
   "exact plane speed" `|u_ref·w₀ + v_ref·w₁|` against the affine jet
   `jet_on` now read: equal as intervals, or does one round where the
   other did not, and in which direction does a difference move
   `leaves_line`'s decision?
3. **Periodicity follows the frame.** No caller that passed periodic
   axes now passes none, or the reverse; `leaves_line`'s copy scan sees
   the same copies on every caller.
4. **`vertex_alone`** is exactly both old spellings at `corner_of` and
   `graph_of`.
5. **What was kept apart** (the copy defences, `vertex_corner`,
   `planes_through`'s first vertex, the lens, the separators' vertex
   lists): each does accept something the shared spelling would not, as
   the PR says; or one of them is the same rule and should have been
   unified.
6. **The `Stuck` loci** PR 7974 returns from these presentations are
   carried unchanged.
7. **The measurement** the PR cites (injective's rows, the tour walk
   byte-identical) reproduces on the head, and a mutant that changes one
   unified expression (say, the line corner's speed scaled by 2) is seen
   by some row or the walk. If nothing sees it, say so: that is a test
   gap on the corner readers' lever.
8. **CI**: the `lint` red on run 46849770086 (`bit-identity-consumer.sh`
   over `crates/geom-brep/src/extent.rs` and `crates/geom/src/cover/tests.rs`)
   is red on the base's own tree and not this diff's.

Local runs: unique signal only — your probes, mutants, the base-versus-
head differential. The suites ride the PR gate; verify the gate's run on
the frozen head (status and head sha) before conditioning anything on it.

## Mechanics

You run in your own cloud session; push nothing to the PR's branch.
Your probes and mutant rows may go on branch
`embedcorner/review-reach-preamble` (never merged). Foreground rule:
never end your turn while a build or test of yours is unfinished; a job
over 600 s goes `setsid`-detached with its PID recorded and is polled in
the foreground.

## Report

≤150 lines: verdict on the ladder (APPROVE · APPROVE-WITH-FIXES ·
NOT-MERGEABLE-AS-IS · REJECT); per claim, HOLDS / FALSIFIED / UNSURE
with evidence; MAJOR / MINOR / NOTE findings, each MAJOR marked
DEMONSTRATED or BY-INSPECTION; then the `## Style` section the style
brief specifies. Name what you executed. Do not name your model.
