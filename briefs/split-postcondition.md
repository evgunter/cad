# Lane `heldrecords/split-postcondition` — each side of a split holds only cells in its closed half-space

Row: `work/heldrecords/the-split-checks-no-postcondition-that-each-sides-cells-lie-in-its-half-space.md` (P1, M). Read it whole. The carry consumes a parted record when its cells reach the cut by a vertex the split decided ON (`crates/topo/src/boolean/records.rs` `reaches_the_cut`). That is sound only if each side holds only material in its own closed half-space, and nothing checks it.

Branch `heldrecords/split-postcondition` off `origin/main`; PR base `main`. PR 7481 (the split's records) is on main now; read its `splitting/finish.rs` changes first.

Owed:
1. A postcondition on each side before its gate. Every vertex the side holds is ON, or on the side's half-space by the reduce's verdict. And every cell is measured against the plane at the run's band (each face's or edge's own decided reading, not a sample point alone: say what you measure, and why it is sound at both scalars). Where a cell fails it, refuse typed: a new `SplitError` / finish-refusal variant whose name says what failed.
2. Pin it with a mutant that sends a shell to the wrong side (e.g. flip `classify_shell`'s verdict for one shell). The postcondition must refuse, not the later gate.
3. Cost: the check runs on every split. Measure the split-heavy suites before and after, and say what it costs.
4. Evidence: the bar in `briefs/common.md` against `origin/main` (built→refused must be empty, or each one explained as a body that was wrong). Use hosted `probe.yml` for slow sets; you may push `heldrecords/split-postcondition-base` for a clean base probe, and delete it after.
5. Report: head sha, the check's site and what it measures, the mutant, the per-test diff, the cost, `gate ok`. Do not merge.

Review tier: single FULL review.

Standing rules: `briefs/common.md` on this branch.
