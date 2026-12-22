# PR 9814's fix pass (the thin slab's test row)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/thin-slab-trace`, PR 9814, at `89502f537a`. Merge `origin/main` first. No kernel code changes. The review: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9814-review.md`; its probes are on `embed/thin-slab-review-a6831b`. Do not read the other file beside the review.

T is `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`. Every finding below is taken.

1. **The loose pairs' cause (MINOR 1).** T and the tracker row say the two pairs refuse because nothing certifies where a *moved* body's trim lies. The review shows a slab extruded in the turned frame, never moved, refusing the same pairs with the same bracket, and one moved body clearing one. **Trace it**: which reading declines on the unmoved body, and why orientation decides it. A few cells at f64 are enough. Then:
   - say in T and the row only what the trace shows;
   - file the kernel gap as a row (P2 if a valid part 0.4% past the band refuses on an ordinary turned extrusion, with the bracket) or add to the row that already holds the cause;
   - correct the claim, wherever it appears, that `placement-reads-no-trim-error-…` lands with PR 9718: it is on main.
2. **The loose pin must see looseness (MINOR 2).** Hold the bracket: its high end past the band, or the pair's closed-form distance past it. The pin asked of a pair at the band must go red. No budget stop counts as loose. `(1.1, 1.0)` mirrored `1v1`/`6v1` read `RunCuts` at `Interval` once, unoptimised: decide what the pin says of it.
3. **Exactly at the band (MINOR 3).** The kernel's comparison is `>=` (`predicate.rs` `sign_within`), and T requires `Embedded` where the distance equals the band to the bit. Say in T, in a line, that a distance decided at the band is read clear, so the admission is for poses whose rounding leaves it under or undecided. File a P3 row: DESIGN says "more than" in `[topology.tiers]`, and both "above K·ε" and "at least K·ε apart" in `[verdicts]`, while the code reads "at least". Quote all of them. Do not edit DESIGN.
4. **What "turned" tests (MINOR 4).** On the edge it is now the moved body, as "mirrored" is. Where the door builds the slab in the turned frame at every ε you run, ask that one; where it does not, say so exactly, and why. The module doc's "where the doors do not decide it" has to be true. At f64 on the edge, one ε where the in-place slab builds is worth a case of its own if it costs under two seconds.
5. **The other ε rows (NOTE 1).** At 1e-6 and 1e-12 only the loose pin notices the part ask gone, and it will be re-pinned one day. Give those rows a check of their own that goes red with the ask off.
6. **Figures (NOTE 2).** The row's distances are of the bodies the row asks. Correct the mirrored and turned ones from a run.
7. **Types, not strings.** The admission and the pin read the typed verdict; the string is for the message alone. One spelling of "on the edge". Name the loose pairs by what makes them loose (the wall whose far edge has its feet outside the cap), not by key name. If "turned" still means two builds, the case says which it is, not a macro flag.
8. **The door asks on after it has refused (NOTE 3).** About 22 of the f64 row's 27 seconds are asks after the refused pair. File it as a row with those numbers: should the door stop at the first refused pair, given that it reports the first? Say what else reads the later pairs. Do not change the door.
9. **Citers.** Sweep `work/embedcorner` and `crates/` for text that rests on "never a refusal naming an end face", and correct what is no longer true. `MAX_CELL_PAIRS` restated in three sweep test files: file a P3 row unless one stands.

**Mutants**, each red on a named row, at the default ε and once at 1e-6: the part ask off; `1v1`/`3v1` at half; the admission widened; the loose pin asked of a pair at the band.

**Checks:** the file's rows at the three ε, sweep's clippy, fmt, `scripts/run-gates.sh`, `work.py lint`. Re-time the rows for the nextest comment. Update the closed row's "Repaired" section in place, so it tells one story.

Marker: `THIN SLAB FIXED <head>`. Then hold the head still.
