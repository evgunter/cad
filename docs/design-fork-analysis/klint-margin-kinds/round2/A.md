## A, round 2: I moved. Build no column.

**Recommendation:** B's principle, with one form everywhere: **floor at zero**, not `Band::padded`. A site that asks "are these further apart than the pad?" decides `max(gap − pad, 0)` on the run's band. k-lint learns nothing new, and rule 4 leaves the live lint.

**What moved me:**
- **Every live site I know acts only on "past the pad".** My column preserved a negative number that nobody reads.
- **My `Tilt` claim was stale.** Its lever is now the spans' reach (`span_reaches`, `pose.rs:1608`), not `L + 2e`. That was my best case for arithmetic over a site fix.

### 1. Does it change a decision?

Flooring keeps Positive: `max(x, 0) ≥ Kε` exactly when `x ≥ Kε`. Padding the band also keeps it, up to rounding.

| site | acts on | floor | padded band |
|---|---|---|---|
| `Gap`, `apart_along` (`separating.rs:388`) | Positive | works | works |
| `GateBoxSide` (`classify.rs:123`) | Positive | works | works |
| `SideFaceReach`, `reach_clears_on` (`:139`) | Positive | works | works |
| `SideFaceReach`, `reach_not_across` (`:164`) | not Negative | **must not floor** | not needed |
| `Parallel`, `past_less` and `held_off` (`pose.rs:2176, 2448`) | past the far edge | works | no: pad scaled by a computed rate |
| `PastEveryReach` (`solid_contain.rs:1398`) | Positive | works | works |
| `DepthGapRead::Gap` (`depth_gap.rs:276-283`) | Positive | works; floor in `clears`, since `clearance.rs:8745` also reads these gaps | works |
| `PieceClearBy` (`on_carrier.rs:1917`) | also hands back its reading (`Near(read)`) | read the callers first | no: computed radius |

- `reach_not_across` holds no ε: it adds the pad back. It should read the bare gap, under its own name.
- `Parallel` is safe because `BandEdge::Far` already answers "no" to a point in band and stays open only where the reading may reach +Kε (`curve_pair.rs:1078`). Flooring leaves that upper end alone.

**Why floor rather than pad the band:**
- It covers `Parallel`, so there is one rule, not two.
- It leaves K alone, so B's offer fix is not a prerequisite.
- B says the band removes in-band readings on the negative side. For a bare gap it moves them: a 30ε overlap, definite today, lands inside (25ε, 34ε) and becomes rule 1.
- The pose already does it (`pose.rs:1938`), and `less_reach_floored` states the meaning.

**Caution:** `depth_gap.rs` notes that `max` drops a NaN. The floor must keep poison, or an invalid margin records as a clean zero.

### 2. What is the column still for?

Nothing measured. It would only recognise a future site that subtracts a pad unfloored. Such a site flags at contact, which is the right prompt.

### 3. Which statement is true of a contact?

Zero, read as "no distance past the pad is shown". `depth_gap.rs` already says it: a gap that is not positive "says nothing".

Something is lost. Overlap depth leaves the K stream, so a 10 µm overlap that flags today goes quiet at these sites. I accept that: an overlap along one direction is not evidence that solids overlap. The verdict record also turns Negative into Zero there. I found no reader acting on that sign at these sites, but did not trace the verdict-diff consumers.

### 4. What now?

- **Decide now:** withdraw PR 9460's declared kind, and add one sentence to `[tolerance.margins]`: a clearance less a pad is a lower bound on a distance, and is floored at zero. Both need Ev.
- **Build now, small:** the floors above, except `PieceClearBy`, each with an old-equals-new check on its answer.
- **Can wait:** deleting rule 4 from the live lint, `PieceClearBy`, B's "multiple of ε" diagnosis.
- **More urgent, separately:** the growth in rule 1. This work does not turn the gate green.

### 5. The others

- **B** saw that the margin was the flaw, where I built machinery around it. B also found `DepthGapRead::Gap`, the pose precedent and the offer defect. B's objections to my probe (extra arithmetic, `f64` pads missed, a mixture preserved) stand.
- **C** separated clearances from refinement stop tests. C's objection to the band, that it changes what the kernel decides site by site, is answered by the table for the sites traced.
- My objection to C, that a forgotten door is silent, applies to flooring too, but there the result flags.
- **PR 4567** carries partly. It concerned error bounds, but "what is the benefit?" fits any kernel feature that serves only the lint, mine included.

### Confidence

- No declared kind: **sure**.
- No column: **likely**, close to sure.
- Floor over padded band: **likely**. If Ev wants small overlaps to keep flagging, the band is better wherever the pad is a plain width.
- Decisions unchanged: **sure** for the Positive-only sites, **likely** for `Parallel`. All from reading; nothing was run.