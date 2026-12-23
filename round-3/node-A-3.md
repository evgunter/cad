# Designer A, round three

**Build the rule as B and C state it, with C3 unchanged. The README draft is true but leaves out two conditions and one cost; wording below. Confidence: likely.**

## 1. C3: no, leave it alone
I withdrew my C3 change in round two and still do. It is unprototyped, and B's version turned three rows red.

What stays wrong without it (inferred from B's and C's runs, not measured by me): the *search* still reads a sign below ε.
- It no longer refuses on that sign, but the sign decides which curve it returns: the row, or the exact arcs beside it.
- Where it cannot tell them apart it still escalates (`SideCoincidence`).

That is a `[coincidence]` leftover in C3. File it as its own item.

## 2. Strongest attack on the rule
**C's table does not break soundness.** The slope is one-signed over the box, so each line across the wall holds at most one solution, and φ is monotone from the row to it. Every exact arc in the box is therefore joined to the row through wall no farther from the partner than the row is. The 22.5 mm strip is ε thick.

**The attack that lands is that the edge count now hangs on a sub-ε sign in the search.**
- With dips of 0.45 ε, the search returns two arcs 22.5 mm into the wall (B measured that the search answers the arcs).
- With lifts of 0.45 ε, the exact section is three touching points, so the edge can only be the row.
- A rigid move of rounding size can turn one pose into the other. The same model then builds as one edge, or as two arcs with slivers 22.5 mm wide and under ε thick.
- Today the row refuses in the first case, so the fork exists but is loud. Under the rule both builds certify, and rest would accept either curve.
- Each result is valid within ε, and PR 9337's "cannot disagree" sentence goes, as C says.

I think the rule should still be built, because this fork lives in C3 and not in the certificate. Ev should see it stated as the cost, with the item from section 1 as its fix.

**Two smaller points:**
- The closed cover still compares sup|φ| over the slope, against the box's depth instead of ε. At slope 20 ε the box has to be more than 22.5 mm deep, or it refuses. The quotient has moved to a place where it is harmless; it is not gone.
- "Within ε of the partner" for the strip is in φ's measure. It is a distance only where the partner's form has unit gradient, as the Zero decision already assumes.

## 3. README-draft.md
**The paragraph "A spline wall's row that is within ε": true, not complete.**
- **The far face is missing.** "Any curve beside it" is too wide: only solutions the cover holds short of the box's far face (or the wall's opposite side) are joined to the row. One beyond is another branch.
- **"The certificate does not ask how wide the strip is" is not quite true.** It asks that the strip stays inside the box.
- **The last sentence hides the cost.** A search that *can* tell the exact curve from the row returns that curve, and it certifies too. Say so.
- **"Is the edge there" needs its condition:** the carrier has to run along the row within ε.

Suggested text:
> A spline wall's row that is within ε of the partner can be the edge there, whichever side of the partner it is on, when the carrier runs along it within ε. The wall has to leave the row with a slope of one sign over the tube, except at an end where the two surfaces touch, and every curve in the tube where the stored surfaces exactly meet has to stop short of the tube's far face. Each such curve is then joined to the row through wall that is itself within ε of the partner. That strip is a coincidence ([tolerance.epsilon]), so the curve is no second branch, and the certificate asks only that the strip stay in the tube. Either the row or such a curve certifies as the edge, and which one a search returns is its own question (C3); where it cannot tell them apart it escalates.

**The bullet "An edge is placed by its distance from the surfaces": true and complete.** One clause to add after "the one piece of their intersection in its tube": "(pieces joined through a coincident strip count as one)". Without it C's two-arc case reads as a contradiction.

## 4. Rows that flip: two, not three
B and C are right. My third, `ssi::one_arc::tests::a_side_within_the_band_whose_cover_reaches_past_eps_holds_no_piece`, is an artefact of my prototype.
- Its carrier crosses the wall's interior (u = 0.1, v from 0 to 1), so the rule does not open for it.
- Its first assertion calls `side_piece` directly, where my prototype had no carrier and assumed it tied. That assertion failed (measured, ε 1e-12).
- Its end-to-end assertion, that `one_arc` refuses, should still hold (inferred: the test stopped at the first assertion; the interior-carrier fold rows do refuse in the same modes).

So the two real flips are `…locus_wanders_past_eps_refuses_at_rest` and `…slope_across_it_dips_refuses_by_its_cover`. The third needs its `side_piece` assertion restated once that function takes the carrier's tie; nothing it guards is lost.

## What would prove me wrong
- A pose where the search returns the row in one build and the arcs in another, and a later operation (a third face through the strip) succeeds on one and fails invalid, not typed, on the other.

Not run this round: anything new. Sections 2 and 3 are read and derived from B's and C's tables.
