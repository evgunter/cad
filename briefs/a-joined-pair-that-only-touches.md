# Unit: a union that built refuses `JoinedRestUnread`, the area reading `TouchingBoundary`

**Row:** `work/scalar/a-union-that-built-refuses-joined-rest-unread-at-a-touching-boundary.md` (P1). **Base:** main at `8d69abbd060cf72b9c3772860e95b197c411e9f7` or later. **Branch:** `scalar/a-joined-pair-that-only-touches`. Say `scalar: …` in the PR's title.

PR 11129 made every op ask, of two faces that it joins into one solid, whether they rest on each other over an area (`Held::joined` in `crates/topo/src/boolean/ops.rs`; `joined_rest`, `opposed_rest`, `opposed_area`, `rests_over_area` in `crates/topo/src/census.rs`). A pair not certified to share no area refuses. Twelve orders of two unions of plain leaning solids, which built at the right volume, now refuse because the region door answers `TouchingBoundary` and nothing after it decides.

## First: what the pairs are (report before you build)

1. Repeat it. The program is `analysis/splice/joined-run-battery/review2/rv9_random.rs` on the branch `splice/review2-11174-extra-record-row` (its README says how it is run), `RV_SEED=1 RV_N=40 RV_ONLY=15,28` at ε 1e-9.
2. For each distinct pair of faces: their loops in the shared plane, which way each faces, and by your own arithmetic, apart from the kernel, whether they share an area, a stretch of boundary, or a sliver as wide as the band. Then what each reading in `opposed_area`, `rests_over_area` and `stand_clear` says of it, and which one ought to have answered.
3. How common it is. Over more seeds, count the unions that main just before PR 11129 (`git log --first-parent`, the parent of `5a9ab4d7f53`) built and main refuses now, by the reason in `RestUnread`, and say what part of all the unions that is. Two trees need a target directory each, and a check that both printed something.

**Send me that report before writing the change**, unless the answer is a plain defect in one reading, in which case go on and say so in the same message.

## Then

- **They share only boundary:** some reading has to certify "no area" of two faces that meet along a stretch of boundary and lie on opposite sides of it. Ask why `face_interiors_meet` does not: it is the reading for that. Mend that reading, or say why it cannot be the one. No new tolerance, and no reading that turns an undecided area into none: a wrong "no area" is a crack inside a solid, which neither the volume nor tier 3′ shows (it shows in the *surface area*).
- **They do rest:** the refusal is right, and its name is the poorer one. Then the reading that should have certified the area is what to mend, so that it refuses by `TouchesItself`, and the row says that those unions were wrong before.
- **A sliver in the band:** say so. That is a refusal the kernel means, and the question is then what the op could join instead. Stop and report.

Before you change a construction, find the tracker row or README clause that says why it is as it is. Who else calls the function you change, and which of its callers *swallow* a refusal? `declared_overlap` serves the census and the confirm pass too: what the one records the other must confirm.

## Rows

- The scenes above, reduced to the least union that shows it, in every order; held by volume **and** surface area.
- The other side of the fault: a pair that does rest over an area beside such a stretch of boundary still refuses, with the finding named, so that a reading that calls everything apart goes red.
- One mutant for each line that decides, behind an env switch, never committed; say which row kills it.
- Default ε, 1e-6, and 1.37e-12 (the least admitted), through nextest.

## Before you call a head ready

`cargo clippy --workspace --exclude viewer --all-targets --features topo/test-support --keep-going -- -D warnings`, `bash scripts/run-gates.sh`, `topo`'s census, rest and seat rows, and `sweep`'s `an_op_never_joins_two_pieces_that_rest_on_each_other` whole. A row you have written and not run is said to be so.

PR 11219 (`scalar/a-corner-on-record-clears-the-touch-and-not-the-wall-fixes`) is about to merge and changes `census.rs` near by; merge main when I say it is in. SPLICE's PR 11174 answers the same twelve as main does; it does not change this code.
