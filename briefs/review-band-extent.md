# Review: PR 9356 (embedchart/band-extent), frozen head 655c668330

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator.md` (retitled to the torus band's v extent). Design: `briefs/design-band-extent.md` (both designers chose F1 and rejected F2). This PR lands the narrow F1 form. Read the PR body whole.

The change, in `crates/topo/src/injective.rs`:
- `face_extent`: on a periodic axis where the loop closes (`b.closes`) and its hull spans less than a turn, the hull is kept as the axis's bound. Before, `wraps()` read it as winding and left the axis free.
- `Extent` becomes `Known([Option<(f64, f64)>; 2])`, a bound per axis.
- `sheets` places a periodic bound on the copy the cell meets. It returns `Missed` where the cell meets none and `Local` where it meets two.
- The face's side comes from the lift. `lines_within` refuses Structural where the bound contradicts the parallels' face sides.

## A: soundness
- **The bound is right.** Is the closing loop's hull, kept on v, always a sound bound for the face? Cases:
  - a loop that closes in the chart but whose face is the complement, the side above the band, not below it;
  - a hull that straddles the seam on v;
  - a loop that spans exactly a turn, or a turn less an ulp.
  Can a face that reaches past its hull be clipped? Try to build a certified body that a wrong clip passes. Start from the bar bodies, then vary them: mirrored, turned, off-grid.
- **`sheets`' copy placement at Interval.** A cell that meets one copy only up to rounding: is it Missed, Copy or Local, and is each sound? Make sure no cell is wrongly read Vacuous.
- **The face side from the lift.** Is the region invariant `Known` rests on really met for every closing loop? `lines_within`'s contradiction check: can a wrong side pass it?
- **The 1e-12 residue.** The lane re-pinned the mirrored T∪P/T−P to EMBED's carrier row: ψ ±6.23e-12 against the band zero 1e-12, the cell an ulp past u = 2π. Check independently that this is the carrier's enclosure and not this change's bound. Does the refusal survive with F1 switched off?
- **Mutants.** Re-run at least M2 and M3. Name a guard no row distinguishes, and mutate it.

## B: contract, couplings, evidence
- **Coupling:** `sheets` can now return Missed, or Copy on v where it returned Free. For every reader (the stored branch of `present_chart_in`, `unplaced_line`, the curved and corner presentations, EMBEDCORNER's code), verify by inspection, with file:line, that this is handled. No arm's choosing logic changed.
- **Docs.** `face_extent`, `Extent` and `sheets`: present tense, and accurate to the code.
- **Evidence.**
  - Census: 279 asks, the same before and after.
  - Tour: 85 bodies, identical.
  - The bar: 10 → Embedded at the default ε and 1e-6, and 8 at 1e-12.
  - Torus suites: 85 tests at three ε.
  - Is the `TMP_NOF1` before-build a fair baseline?
- **Main reds named.** Check that each is red on main, and that it has a row:
  - `the_pierced_ring_waits_on_its_caps_plane`: work/green/main-red-the-torus-wall-rows-moved-poses-are-not-finished-bodies-at-1e-12.md;
  - `a_band_pose_under_the_tubes_top…`: work/embedwalk/curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented.md;
  - `a_general_pose_builds_to_its_volume` (1e-12): possibly work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md.
  The PR body should cite them.
- **Tracker.**
  - The P3 seamless-band row: real and well scoped?
  - The evidence added to EMBED's carrier row.
  - The line in work/embedwalk/log.md, another program's log. Flag it if that program has asked that its log not be written from our PRs.
  - Lint.
- **Rows and pins.** The four new presentation rows, and the bar's re-pin: are they derived from geometry?
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/band-extent-review-<a|b>`. Don't merge.
