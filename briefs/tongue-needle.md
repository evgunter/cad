# EMBEDCORNER: tongue-needle (implementer brief, trace then fix)

- **Branch:** `embedcorner/tongue-needle`, from `origin/main` (`8bb750d9d5` or later).
- **Common terms:** `briefs/duet-common.md` is binding.
- **Review tier: DUAL, letter M.** A needle's corner reading certifies the pair.

**Unit:** `work/embedcorner/the-control-tongues-needle-face-is-never-presented-beside-its-corners.md` (P1, M). Read it whole, both dated sections.
- The control tongue (`the_tongue(5·band, 1e-2, 0.2, 1.5)` in `crates/topo/src/tongue_rows/rows.rs`) is a valid all-plane body that the verdict door refuses at both scalars. On main as of 12-13 the body refuses at `B`, `G` across `S1–Tb`: `Uncertified { B, G, Edge, Departure }`.
- The A, G trace (12-06): G, a plane needle whose far vertex stands five bands over the line S1–Ga (corners about 5e-8 and 1e-8 rad), is never presented beside its corners; `Local` exits at the corner cone's `positive((1−x)·l, SELF_INTERSECTION_SPAN)`, the three-line corner's sliver-triangle branch, and cells holding vertices other than the corner's.

**Witness:** `tongue_rows::at_{f64,interval}::rows::the_control_tongue_is_never_told_it_crosses` (pinned at those refusals). This runs on main: trace it locally in `topo` (one test, a tight loop) or by `probe.yml`.

**Trace first:** re-measure on current main (later units may have moved it), then trace `B`, `G` cell by cell to the exit and the quantity that decides it, and say whether A, G, B, F, A, F and F, G stop at the same readings. Then fix where the defect starts. A needle whose corners open below the band may genuinely be undecidable at its corners: if so, the answer is a refusal with its own named reason, argued, and you report it as a possible design question rather than conceding a width.

**Guards to pin**: every guard your soundness argument rests on, each with a mutant and a red row. The pinned refusal rows move only with a stated reason in the PR body.
