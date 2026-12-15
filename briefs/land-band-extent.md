# EMBEDCHART: land F1, the extent of a closing loop on a periodic axis

Implementer lane. Discipline: `docs/prompts/implementer-discipline.md` and `briefs/trace-then-fix-common.md` (no trailer). Row: `work/embedchart/a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator.md`. Base: main `2abdd9c7fa5e64d94e0ec11edbcb5c245b36b4cd` or later.

Read both designer reports first:
- designer 1: `git show origin/embedchart/design-band-extent-1` (its notes and prototype at 8208adde8a);
- designer 2: `notes/design-band-extent-2.md` on `origin/embedchart/design-band-extent-2`.

## The ruling (reconciled; local, no Ev question)
Both designers recommend F1 and reject F2.
- **The defect:** the bar's torus faces are seamed. Their outer loop closes in the chart (`Boundary::closes`), but `wraps()` reads "the hull spans a turn" as "the loop winds", so `face_extent` drops the `v` hull it knows.
- **Land the narrow form (designer 1's):**
  - On a periodic axis where `b.closes` holds and the hull spans less than a turn, read the hull.
  - Place it as `Known` places a periodic axis: the copy that the cell meets, moved by whole turns; `Missed` where it meets none; `Local` where it meets two.
  - The axis whose hull spans a turn (the seam's) stays free.
  - The face's side comes from the lift (the loop's bounded side), checked by `lines_within`.
- **Type:** replace `Extent::{Known, Wraps}` with one value per axis (designer 2's Free / Within / Copy, or designer 1's `[Option<(f64,f64)>; 2]`; your call), so the copy-picking code is written once. Shape it so designer 2's general form (a truly winding band, decided by the rims' winding sign) can be added later without another reshape.
- **Out of scope:** the general winding-band form. It needs new `Boundary` data in `clearance.rs` (EMBEDWALK's), and no witness needs it. File it as a P3 row naming designer 2's rule.
- **Docs:** `face_extent`'s "a line held on the periodic axis of an extent that wraps is not read" becomes "…whose loop winds". Also update `Extent`'s doc. These are code docs only.

## Steps
1. Implement it. Check `periodic_axes` for closed NURBS nets: does anything besides the torus have two periodic axes?
2. Rows, unit, in injective.rs (designer 1's list):
   - (a) the complement face, hull [π/2, 3π/2]: Missed below, On above, and the reverse for 4v1;
   - (b) a cell of 4v1 straddling the notch floor v=0.41 near u=π must not read Vacuous;
   - (c) a hull contradicting the face sides refuses Structural;
   - (d) a cell a turn up in v reads On.
3. The bar's Interval pin: Embedded in every pose at the default ε and at 1e-6.
   - At 1e-12, trace the mirrored `T ∪ P` / `T − P` refusal (Departure across 15v1) before pinning. Pin it to what the trace shows, re-homed to a row if it is a separate class.
   - Both designers saw the same refusal there.
4. Mutants (designer 1's M1–M4): drop `closes`; drop the less-than-a-turn guard; use Within for the periodic axis; lines_within not reading the periodic hull. Each must redden a row.
5. Evidence, because turning cells Missed changes verdicts:
   - topo's injective suite;
   - every torus suite (`a_reflex_corner*`, `a_torus_wall_corner*`, `germ_*torus*`, the revolved-notch rows if they fit);
   - the census door on topo, before and after;
   - the tour walk, before and after.
   Report every moved verdict, each with its reason.
6. Tracker: close the row, retitled at close with a present-tense title. File the P3 winding-band row. Add a dated line on work/embedchart/log.md. Note on work/embedwalk/log.md that the walk's verdicts move on torus faces whose loop closes, with clearance.rs untouched.

PR when gate ok, then report to @parent. A dual Opus review follows.
