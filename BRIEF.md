You review PR 12392 of evgunter/cad (branch shell/flanged-tube): a shell opens at a round wall beside a flange (a flanged tube, a bobbin, a dome or a cone's tip on a wider disc), where it refused. One full review: claims to falsify, and style.

FROZEN HEAD: 2505e0df1bbdd92afac170162c850fe370403331. Merge base with main: caaaed7ee50d06f144eec642473cca9d8682c961. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), O4 in crates/geom-brep/README.md (*Opened* above all: a shell is the body less its offset inward; flat rims; a wall that stands up beside the opening keeps its thickness), crates/topo/src/shell.rs (`band_between_boundaries`, `region_at`, `runs_on_from_a_pole`, `RimNaming`, `CavityGate`), crates/topo/src/shell/outline.rs, crates/editor-core/src/names/emit_shell.rs, the PR's body, comments and threads, and the tracker rows that the diff touches.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. Every body is the drawing's less its hollow's, by a closed form that is not the code's own: the tube with its flange at either end, the bobbin, a cone's and a ball's neck, a lipped bore, a flanged void, a short wall, at several thicknesses.
2. The pole: a dome and a cone's tip on a wider disc, and a void of each. The row that used to refuse (`a_bulging_cap_whose_cavity_meets_the_sphere_below_the_wall_...`) opens now: was the old refusal right about anything that the new answer hides?
3. Which region each band lies in is read at each end by itself, from a decision that cannot be wrong in silence: flange heights just above, at and below what matters, a flange narrower than the wall, a flange on each side of different size, a groove in place of a flange, a conical flange, a flange that leans in, a filleted foot.
4. The opened face's key stays with a band in its own region, or dies and says so. Nothing (names, records, lineage, another opened face) still points at a dead face. Several openings in one call: the narrow wall with the plain end, with the flange's top, and both ends of a bobbin.
5. The cavity gate is asked of every body that this PR lets through, at every scalar, and only through `CavityGate::asked`. Find a body that main refused, that opens now, and that crosses itself in silence.
6. A plain tube, a half shaft and every body that opened before are unchanged in volume and names.
7. The names: rims, seam pieces and wall ends are stable when a dimension changes, distinct when several, and right after a save and a load; the document's rows in `lib_g17_shell_node.rs` would go red if two were swapped.
8. The refusals say true things and what to change: `OpeningTouched`, `OpeningFilled`, a wall of two half faces beside a flange.
9. The same at 1e-9, 1e-6 and 1.37e-12, at sizes from millimetres to tens of metres, off the axes, and read back from STEP.
10. Mutate shell.rs in places that the body's table does not list. Which live? `BandCornersOrdered` is reached by no row: can you reach it, or is it dead?
11. Structure. shell.rs grew by some 300 lines. Beside straight walls the same shape was handled already: are the two now two surgeries for one rule, and could the round one be the general one? Look for copies before you decide that there are none.

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, committed to your branch as REPORT.md and pushed, and handed back whole as your final message:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) as far as you can read them. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
