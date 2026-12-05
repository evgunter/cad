# PR 8033 — addendum fix list, part 2 and last (orchestrator, 2026-12-05)

The second addendum review is in: its one blocking finding is the
`section-trims` override, which `06c254b763` already cured (the viewer job
is green on hosted run 47525812360). With that it approves with fixes.
Part 1 stands as written; these are added. After them: merge `origin/main`,
ONE push, report.

## The two reviews disagree on item 1, and item 1 stands

One reviewer DEMONSTRATED that with the piece-break cut off, minted thin-ring
equator arcs refuse (part 1, item 1). The other argues by reading that the
cut is dead, since no soundness rests on it and halving now splits a wide
part everywhere; its probe drew no torus-minted arc. Both can be true: the
cut carries no soundness, and it is what lets those arcs answer inside the
budget. Reproduce the probe yourself before you write the row. If the head
answers and the mutant refuses, item 1 goes ahead and the cut's paragraph
says exactly that (not needed for soundness; what it buys). **If you cannot
reproduce it, stop on that item and tell me what you see.**

## Items

9. **Nothing holds the budget's soundness.** A mutant that DROPS the parts
   still open once the budget is spent (`if read >= PART_RESTRICTIONS {
   break; }` after the push in `part_stretches`; unsound) leaves every row
   green, `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`
   included: its "Breaks if" covers only a refusal. Make a row go red on that
   mutant by reading the bound against the truth where the dropped parts
   are: the chart map's derivative, densely sampled over the asked span, on a
   net that spends the budget and answers, with the fast stretch in a part
   that is still open when the budget ends. Extend that row or add one; say
   in its "Breaks if" what it now holds. Add the mutant to the table.
10. **A second undeclared survivor**: "a weight not certified positive, boxed
    anyway" survives, the twin of your declared survivor (a) on the same
    premise. Put it in the table beside (a) with that reason.
11. **`HALVING_DEPTH`'s doc** argues the cap is harmless by naming two
    refusals in another crate (`trimmed::MAX_SPHERE_EDGE_CHORDS` /
    `ChordBudget`, `ceil_count`'s `MAX_COUNT`). Nothing ties those numbers
    to this one, and the first two are being retired by the unit stacked on
    this branch. Say what the constant rests on in this crate's own terms
    (what a part at the depth is, and that it is read as it stands) and cut
    the rest; the argument about the mesh belongs in the PR body.
12. **"Measured, not proved" has two homes in source** (`part_stretches`'
    doc and the lemma paragraph). One in source, the other pointing at it;
    the tracker row and the PR body keep theirs.
13. **`Levers` carries three readings under one type** (the box's, the
    hull's, and `tube` / `tube_far` reading the box's `rho_hi` and `z` with
    the hull's `rho`). Say on each field which reading it is. If one notion
    per field falls out of item 4's change, take it; do not restructure for
    this alone.
14. **The stand-down text bakes a measurement and a date into source**
    ("took 849 s … when it last passed (2026-12-05)"). With item 8 these
    lines change anyway: the text names what is not asserted and why in a
    clause; the times live in the P3 row.
15. **`subnormal-weights-read-through-singular-set-off-the-axis` overstates
    in its title**: both reviews find only the least subnormals refuse
    (5e-324, 1e-323; 1e-320 and up answer; none in 5,400 nets at ±1 … ±20
    decades). True the `title:` and the body; keep the id.
16. **Commentary in `speed.rs`' net path** runs about three lines of prose
    to one of code between `net_stretches` and `part_stretches`. While you
    are in it: keep the invariants and what is measured, cut argument that
    belongs in the PR body (implementer-discipline §4). A trim, not a
    rewrite.
17. **PR body additions**: `NetUnbounded` begins at about ±8 decades of
    weight (a reviewer: 10 of 600 drawn nets there, 289 of 600 at ±20;
    typed truly) under "What still refuses"; and the mutant table's
    not-run lines stay marked as such.

Recorded, no action asked: the clock row stays the budget's holder (both
reviews would rather a count; no seam is to be built for it, and item 5's
sentence at the row says so); five rows in `speed_net_rows.rs` pin single
measured numbers, so a tightening of the bound re-measures the file.

Item 8 (the 1e-12 rows) is unchanged: the second review would also have
kept a near-pole rod.
