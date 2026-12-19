# PR 9597 (the Boolean's cones): fix pass 2, the last one

Both delta reads on `2d4681764a`: **APPROVE-WITH-FIXES, no MAJOR**. The reports, both at `review/PR-9597/delta-report.md`:
- `oneround/review-boolean-cones-ee349138` @ `a951757352`;
- `oneround/review-boolean-cones-b370f8bb` @ `d762f65041`.

Read both. This pass is rows, a body correction and small cleanups. Discipline as before (`docs/prompts/implementer-discipline.md`). The foreground rule: setsid-detach anything past 600 s and poll it.

1. **The class is wider than the body says (demonstrated).** A circular arc past half a turn has reach > extent (span 4.43 rad: extent 1.6, reach 2). At the door, head decides Out where the base's lever refused (t = 5.5e-9), and refuses where it read On (t = 5.5e-10), in both arrangements. No decided verdict flips to another.
   **Ruling:** the class stays accepted under Ev's word on PR 8299. Both moves sit within an ε window of tangency, and the new Out is right by the same rule.
   - Correct the body: drop "a circle moves nothing" and "the only new verdict is On", and state the arc-past-half-a-turn half with its counts.
   - Add rows with reach > extent at the door (Out decided, and the refusal), so that the mutant "conic at the lesser of extent and reach" goes red.
   - If you find the arc half decides a verdict wrongly, or reaches a body built through the public Boolean, stop and tell me.
2. **Least-of-whole-cone still passes at the edge-edge site** (a mutant taking each line cone's rays, line and flanker to that cone's least extent survives the whole suite). Add a row at that site, a divider whose reach differs from its arm, that kills it. This also covers the other report's MINOR 1.
3. **recl's two rows assert the wrong leg.** `a_curved_flanker…` and the curved-line-across row assert "not refused on link_wedge", but the site refuses on `enters_material` (`Coincidence(CornerBound)`). Assert what the site actually returns.
4. **The debug asserts:** three of them panic in a debug build where release returns the typed invariant. The typed invariant is the loud failure. Make debug and release do the same thing, by dropping the asserts or by returning the invariant in both, and say which.
5. **`cut_reach` renames a neighbour's `ApexRuling` to `CutWithoutFarSide`.** Pass the cause through unchanged.
6. **Style:** take the other report's nine items where they stay in the diff (the fourth type named `Unreached`, `Bound::reach` returning `DividerReach` for an edge, `outside_the_arm`'s doc, the twin test helpers in vtxfac and recl, and the rest). Leave any that reach beyond the diff, and say so. Widen the tie row to more than one offset and axis if that is cheap.
7. **The red `gate ok`** is main's `offer_rows` row alone; keep it disclosed in the body.

Then: run the new rows at the three ε, the mutants for items 1 and 2, topo's and geom-brep's suites at the three ε, the slow rows, sweep, the gates, clippy, fmt and `work.py lint`. Push once and send me the sha. I read this pass myself; no further review.
