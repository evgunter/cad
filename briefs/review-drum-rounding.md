# EMBEDCORNER — review of PR 8032, drum-rounding (single FULL review)

PR 8032, branch `embedcorner/drum-rounding`, **frozen head `d62a42548c`**,
base `embedcorner/reach-preamble` (`2c713e9227`, itself on
`embed/stuck-typing`). Unit
`work/embedcorner/a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth.md`
(on main; not on this base). Read `docs/prompts/reviewer-style-lane.md` in
full: it is the second half of this review and its output section is
owed. Read the PR body (the record of the change), the diff against its
base (`git diff origin/embedcorner/reach-preamble...origin/embedcorner/drum-rounding`),
and the lane's measurements on `origin/embedcorner/drum-rounding-measure`
(`measure/drum-rounding/`).

The change: `graph_read`'s step 1 reads the run of the curve nearest the
cell on the other axis, where it used to require a run meeting the cell.
Falsify, by execution where you can (a probe, a mutant, a constructed
cell), and mark each HOLDS / FALSIFIED / UNSURE with evidence:

1. **Sound.** The proof `present_curved` documents takes `R` as the
   columns times the hull of the cell and the curve, so it never needed
   the run to meet the cell; step 2 (`apart` over `R`'s range, `alone`
   over `R`'s ball) checks whatever lies in the gap. Try to build a cell
   off the curve that the new rule presents on the wrong side: a feature
   (an edge, a vertex, a second run of the same curve, a copy by a whole
   turn on a periodic chart) in the gap or just past it; a cell on the
   far side of the curve from the face; a curve whose nearest run is not
   the one bounding the face's part of the cell.
2. **"The nearest-run choice carries no soundness weight"** (a run in
   the gap would be nearer and be read). Check it, including ties and a
   run that is nearer by its enclosure but not by its exact position.
3. **The mutants the PR reports** (M0 the old rule, M1 step 2 on the
   cell's locals only, M2 `apart` dropped) reproduce, and M1's red row
   goes red for the reason its name says.
4. **Nothing certifies that should not**: the census door's `Crosses`
   and pinned refusals are unmoved, as the PR reports; the tour walk's
   82 of 85 with the four split counts moved.
5. **The diagnosis**: the 168 distance-split `Budget(Depth)` exits were
   children of near pairs whose departure refused, so the fix belongs in
   the presentation, not the walk; and the row the lane filed on
   EMBEDWALK (`a-cell-off-its-face-beside-a-curve-is-kept-and-the-distance-split-reads-its-rectangle`)
   describes a real gap rather than one this fix leaves open.
6. **The rows**: the body rows ask the program's poses at both scalars
   (`work/embedcorner/program.md`); the retired pin's replacement is
   stronger, not weaker; the slow-set entries name tests that exist.
7. **CI** on the frozen head: kernel and app green; `lint` red only on
   the inherited `bit-identity-consumer.sh` (as on the base's run
   46849770086). The mesh-budget job is not this PR's to wait on; do
   not.

Local runs: unique signal only — your probes, mutants, constructed
cells. The suites ride the PR gate; verify the gate's run on the frozen
head (status and sha) before conditioning anything on it.

## Mechanics

You run in your own cloud session; push nothing to the PR's branch. Your
probes may go on branch `embedcorner/review-drum-rounding` (never
merged). Release builds of `sweep`'s and `editor-core`'s `all` crates
OOM in such a container: use the dev profile there, or build only what
you need. Foreground rule: never end your turn while a build or test of
yours is unfinished; a job over 600 s goes `setsid`-detached with its PID
recorded and is polled in the foreground.

## Report

≤150 lines: verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS ·
REJECT); per claim HOLDS / FALSIFIED / UNSURE with evidence; MAJOR /
MINOR / NOTE, each MAJOR marked DEMONSTRATED or BY-INSPECTION; then the
`## Style` section. Name what you executed. Do not name your model.
Commit the report as `review/drum-rounding.md` on your branch and push.
