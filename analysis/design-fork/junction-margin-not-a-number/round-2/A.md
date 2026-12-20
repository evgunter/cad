## For Ev

**Recommendation (likely): adopt B's final state, and I withdraw mine as this row's answer.** The junction and the read door's rule for invalid values both stay as they are. What changes is how a *place* enters the expression graph. A place is a number the code itself chose to evaluate at (geom-core README, DL5.2). Today it enters as an *opaque* node, the "unknown real, nothing known" that a numerically solved value becomes. It should enter as a constant of the leaf, with its own node kind:
- **its enclosure is its point**, for the door and the value channel;
- **the identity test treats it as a free symbol**, so a proven zero holds at every place, not only at the one chosen;
- **the re-valuation instrument makes no claim through it.**

Rule: *a number the code chose is a constant of the leaf; only a number that stands in for a moving quantity is an unknown.* E12 already draws that line ("it gives none where the expression contains a value found by iteration"). The code does not, because both kinds enter through one constructor (`Real::from_computed`).

Terms. *Box*: a box of document parameters; each *member* is one ordinary model. *Read door*: the one path (E12, PR 8459) by which a decision over a box reads a value through its expression. *Invalid*: the operation-by-operation interval is no number; here an `atan2` was handed a box that holds the origin. *Junction*: where one boundary edge ends and the next starts. The closure check asks that the two ends agree there: axial gap plus radius × the short turn about the axis, within 3ε. *Leaf*: one box the driver replays the build over.

**1. The mechanism (sure, measured twice).** My first account was wrong on this margin, and B's is the cause.
- I said the door declines because, for an invalid value, it reads first order only and the first-order form of `r²` straddles zero over a wide box. That was an estimate, and I did not run it.
- Re-run here (box arm off, otherwise unchanged): 293 junction asks, 272 Zero and 21 `MarginDiag(Invalid)`.
- Then with only the place entered as a literal (`anchor_step` → `T::from_f64`): **440 of 440 Zero, none invalid**. The door, the normal-form bar and the value channel were all unchanged; the value is still invalid, because a place is the same point either way.
- So the first-order read under the existing `Domain::Checked` decides every junction once the place stops being opaque. What blocked it was the two opaque leaves that `anchor_step` mints, as B traced. Those sit inside the axis point the junction's turn is taken about.
- Both accounts can be "true" only in the weak sense that the normal form is barred for invalid values. That bar does not bind here.
- I did not build my own change with the place left opaque. It no longer matters for this row. I also doubt it would have helped: the normal form enclosed "through its atoms" has no enclosure of an opaque atom either, unless the place cancels out of the projection exactly (unsure).

**2. What this row needs (sure): nothing of my design.**
- The edges' carried sweeps went invalid for the same reason, since they are turns about the same anchored origin. B's run reads loop-whole 90 of 90 Zero, and loop turns all decide.
- What still has no measured case: the 262 `atan2` calls I could not attribute, the `Powi` near 1e180, and the normal-form bar for invalid values. A mechanism that no measured case needs should not be built now.
- `MarginDiag(Invalid)` still means two things ("domain fails at a member" and "the enclosure gave no answer"). That is a real naming defect, but it belongs to READREACH's validity row, not here.
- The test is still red with the literal place: the receipt is unchanged, and something else stops it next. That is not this row's question.

**3. The place: sound as a constant of the leaf (likely), with one thing the comment protects.**
- *What the comment protects* ("so nothing re-values a reading at a place chosen at the nominal values"). The re-valuation instrument (`sym/revalue.rs`, test-only) builds a margin at one parameter point, re-evaluates its graph at another, and expects that second point's own build bit for bit. A literal place stays where the first build put it, while the second build chooses its own place. The bits then differ, and the instrument reads it as a computed value wrongly re-entered as a constant. A plain literal would also let the identity test prove a zero that holds only at the chosen place.
- *Why a constant is still right.* Within a leaf the replay really computes at that one number for every member. So its point encloses what the leaf computes. Under your choice (a) on PR 7852, the leaf's claim is about the real margin, and this margin (a turn about the axis) is the same whichever point of the axis anchors it.
- *Coherent final state.* A place gets its own node kind:
  - its point is its enclosure;
  - it is a free atom in the normal form, so proofs cannot depend on which place was chosen, which is DL5.2's "the same set at every place it could have been", made checkable;
  - the re-valuation instrument makes no claim through it, as it does now for opaque nodes.
  
  The constructor, not each call site, chooses the kind, so every place step (`FROM_COMPUTED_PLACE_STEPS`) is covered at once.
- A plain literal is the cheaper means. It loses the two protections above, so it is the weaker final state.

**4. Ratified text.**
- **E12: no change for this row (sure).** E12 already denies a reading only to values found by iteration, and the code is brought into line with it.
- **DL5.2's place row** says a place "does not leave that operation". Here the place leaves inside the anchored surface's axis point, which later code reads. The *set* is the same at every place, but the representative point is not. I would keep the principle and have the implementer state it, rather than re-word the row now (unsure). It goes to you only if the row has to change.
- My earlier proposed E12 sentence (validity read like a sign, with the normal form opened to defined values) belongs to READREACH's `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`. I now support only its core: an invalid value the door shows defined at every member is read on the expression's enclosure, so it may be undecided. That already follows from E12's "may settle a read, never leave one unsettled" (likely). I drop the mechanism I attached to it.

**5. What moved me.**
- A measured fact, now reproduced by me: with the place constant and the door unchanged, every junction ask decides. My argument rested on an unmeasured estimate of where the first-order read fails, and that estimate is refuted on this margin.
- My premise correction stands, and B agrees: no member's vector is zero; the operand box holds the origin only through dependency loss. So does my rejection of re-spelling the junction.
- My recommendation is changed: from "complete the door's validity read" to B's "a place is a constant of the leaf", with the node kind above as the current means.

## For the orchestrator
- **Runs** (main `3a4eafa818`; ε as the test sets it; all edits reverted, tree clean):
  - Box arm off as the row describes. A print of each `props_chart_junction_closed` outcome.
  - Base: 272 Zero / 21 `Invalid`.
  - `anchor_step` returning `T::from_f64(x)`, nothing else changed: 440 Zero / 0 `Invalid`. The test is still red (same assertion, "should certify SOMETHING").
- **Next for a probe lane**, as B said:
  - With the literal, find the first escalation per replay (`drive::classify_replay`).
  - Run the suite with the `sym-revalue-testing` feature and the literal, to see whether the re-valuation instrument flags places. That would confirm what the comment protects.
  - Rebuild the certified leaves' members at f64.
- **Unit shape:** a `SymOp::Place`, or a `from_computed` split into "place" and "proposal" doors. Enclosure = point; normal-form atom; revalue → no claim. Then re-measure this test and M22e2's three-parameter plate. A3's figures, reported to Ev on PR 7852, read *every* opaque on its value, so they overstate what the built door does. Re-take them with places as constants and solved values still opaque.
- **No Ev question needed for the unit**, unless the implementer finds DL5.2's place row must be re-worded.
- **Correct the row:** "the door reads … which an invalid value does not reach" is false (B). The M22b "rounding-size vector" description is false (both reports). Strike the second option.
