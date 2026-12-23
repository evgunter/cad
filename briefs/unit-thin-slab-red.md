# Main is red: a thin slab's loose pair spends its run cuts

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/thin-slab-spends`, from `origin/main`. Push only to it. This is a red main, so it comes before everything else, and a small right answer today beats a large one tomorrow.

**The row**, with the bisection: `work/embed/main-red-a-thin-slabs-loose-faces-spend-the-run-cuts-since-pr-9890.md`. The refusal is right either way. What went is the bracket: the pair is refused `RunCuts`, where `a_thin_slabs_end_face_is_read_whole` pins a bracket about its true distance (`Row::spent` lists the pairs that spend theirs).

**Trace it first.** PR 9890 reads a moved body's trim at its own error, where it was read at the whole band. Something that stood down at once can now be asked, and is asked 4,096 times. Which reading takes the cuts, and does each cut bring it nearer an answer, or could it have known from the first that none would come? Compare the mirrored slab with the one at rest, whose trim was read at its own error before 9890 too.

**Then the smallest right fix.** In order of preference:
1. If the kernel now spends cuts on what it can tell it will not decide, stop it there, so that the bracket comes back and the time with it. Say what else that rule reaches.
2. If the finer placement is right to cost the pair its bracket, re-pin it in `Row::spent`, with the reason in the test's own words. A re-pin without the trace is no fix.

**PR 10051** (`embed/rest-feet-run`, in review, frozen at `09db40675f`) deletes the reading that most likely takes the cuts (`by_placement`) and puts `by_feet` in its place. Another lane saw the same pair spend its cuts on that branch. Run the two rows on it as well. If the fix belongs in `by_feet`, say so, and say what main should have until 10051 lands; do not push to that branch.

**Checks**: both rows at the three eps (default, 1e-6, 1e-12); if kernel code moved, `topo` and `sweep` by the common rules, and the time of the two rows before and after. Close the row on your branch.

**Tier**: the orchestrator's read if only the test's pin moves; single, full, letter S if kernel code does.

**Report** as `THIN SLAB FIXED <head>`. Send the trace as `THIN SLAB TRACED` as soon as you have it, and go on.
