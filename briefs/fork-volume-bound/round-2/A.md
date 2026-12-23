ROUND 2 A: a volume against a bound

**What moved me.** Three points from B:
- "Up to ε the volume *is* the bound" is better text than my "room" wording.
- The band stop should carry its cause and recourse. Today it returns `Ok` with neither.
- "Mean" goes from the door's words.

Two rows in `work/clear/` make me firmer on the allowed side (question 1). I still differ from B on part of the `[intrinsic.epsilon]` text (question 5).

## 1. The allowed side: the claim holds (sure)

The band exists because rounding and frame can blur which side of an edge a number falls on. An answer is withheld only where that blur would change it. At 3ε inside a limit the *number* is unknown (zero, or definitely inside?), but both readings give "holds", so the *answer* is known. `[verdicts]` already says so: the band "does not forbid asking which part of the band a length lies in". For `=`, both slivers stay undecided, since there the two readings give different answers.

**The need is demonstrated**, and mostly over a box:
- `an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message`: `≤ 0.45`, where the box's maximum is 0.45. The margin runs from −0.1 to 0. The claim is true at every point, yet it refuses, and no split helps.
- `a-wall-exactly-at-its-required-clearance-refuses-by-budget` (P1) may share the cause. Its own row says that this is unverified, and so do I.

**What it does to a drive:** no certified leaf changes, because assertion rows are left out of the comparison with the witness (`certifying_rows`). But an undecided assertion still refuses or bisects its leaf (`classify_replay`: `SliverTerminal` or `Bisect`). So the one-sided reading moves mass from refused to certified, wherever the claim is true throughout.

**Where it belongs:** the volume door reads this way from the start. Lengths go with the shared decision. Clearances get their own unit, with the first row above as its evidence: the sweep has its own table (`Ask::reading`), and its strict self-intersection question must stay as it is, since there Zero and Positive give different answers.

## 2. The case against us

**The rival at its strongest.** "ε is a promise about points, and a volume is not a point. The kernel holds one described body. That body has one exact volume, and the kernel can enclose it as tightly as anyone will pay for. The author typed a limit. If the enclosure is at or under it, yes; if over, no; if it cannot tell, say so and show the bracket. Rounding is inside the enclosure, so nothing is fudged. There is no lever, no first-order argument and no ratio that looks like the one I struck out twice. And a limit means a limit: you would tell someone their part is within 1 m³ when you have *proved* that it is not."

**The answer.** The kernel has proved it only of the description, and the description is not that good. Every point of it may be out by ε, by the promise the run itself makes. Another description, equally correct, is under the limit. Three things then go wrong for the rival:
- **It contradicts the kernel's own answer about the same part.** Take a plate with 100 m² faces, 0.9 nm too thick. "Thickness at most t" holds today. "Volume at most t × 100 m²" would fail. One fact, two answers.
- **The commonest true claim has no stable answer.** B ran the unit cube at `Interval`: `≤ 1` is undecided there today. Under the rival its enclosure [1 − u, 1 + u] would stay undecided for ever, while the `f64` cube passes.
- **A sign escapes this and a bound does not.** No motion within ε turns a legal body inside out, so its exact sign means something. Such a motion does carry a volume across a bound next to it.

**The plate (200 m² of boundary, 1e-7 m³ over).** To its author: "Your part is over by a tenth of a cubic centimetre. That is what you get by moving its skin half a nanometre, and this model is only drawn to one nanometre. A part drawn just as correctly would be under." If that will not do, they have three moves:
- **Type a stricter limit.** 0.2 cm³ lower (ε times the skin) guarantees that the drawn volume is under the limit they meant.
- **Run at a finer tolerance.** Below 5e-11 m this plate fails.
- **Read the measured volume**, which the report shows beside the bound. It is never hidden.

## 3. How an enclosure ends (`V ≤ b`; `≥` is the mirror)

Let `lo` and `hi` be the volume enclosure's ends less b, and `A⁻`, `A⁺` the area's ends. The places are: **in** (at or below b), **ε** (over by at most ε·A), **sliver**, **past** (over by more than K·ε·A).

| `lo` is in ↓, `hi` is in → | in | ε | sliver | past |
|---|---|---|---|---|
| **in** | holds | holds | refine | refine |
| **ε** | – | holds | refine | refine |
| **sliver** | – | – | **stop, undecided** | refine |
| **past** | – | – | – | fails |

- **Holds**: `hi ≤ ε·A⁻`. Where `hi ≤ 0`, no area is needed at all.
- **Fails**: `lo > K·ε·A⁺`.
- **Stop, undecided**: `lo > ε·A⁺` and `hi < K·ε·A⁻`. No narrower enclosure changes that.
- **Refine** runs until one of those, or the budget or floor. Then it is the `Undecided` refusal with its bracket.

I agree with B that a sliver and a Zero together refine. Today `relation_step` stops there. The volume door reads one area, so it needs both ends. (sure)

## 4. `Contains`

- **`Contains[c, c]` is the `=` of a length assertion.** Both ends hold exactly where |V − c| ≤ ε·A, and one fails past K·ε·A on either side. (sure)
- **Reversed ends** are judged by comparing the two numbers: refused where `lo` is certainly above `hi`, before any surface is read. The document's clearance door does this (`EmptyBand`, in editor-core). (sure)
- **No fourth relation.** An `Equal` would be a second spelling of `[c, c]`.

## 5. The words

**`[intrinsic.epsilon]`**, last sentence:

> A quantity that is not such a distance decides nothing against ε: a shape's mean width or mean thickness is the distance of no point. ε reaches a derived quantity only through its points, so an answer about one is in doubt only where moving every point by at most ε could change it.

I keep the second sentence where B would write "a difference of measures over the boundary … is such a distance". B's names today's means. Mine is the principle, and it also explains why a sign has no band and why an area has no such reading.

**`[tolerance.measure]`**, replacing from "The door refines" to the end of the first bullet:

> A volume is held against a bound by the least distance some point of the boundary must move for the volume to reach it (today, to first order, the difference over the boundary's area). Up to ε it is the bound, and `≤`, `≥` and `=` hold; past K·ε on the wrong side the claim fails; only between those is it undecided. A sign is read off the enclosure alone. The door refines where the enclosure is widest until the claim is decided, no narrower enclosure could decide it, refinement stops paying, or the budget is spent, and records the decision at every round it asks.

**What goes:** "the enclosure lies wholly in the band"; "mean" before "boundary displacement"; "its measures" in "defines its measures only to ε" becomes "a volume". If Ev agrees on the allowed side, ERROR-DESIGN E7's "a sliver" becomes "a sliver on the wrong side of the bound", for clearances only.

## 6. The plan

| Unit | What | Waits on | Ground |
|---|---|---|---|
| **1** | The quotient gets its own `Margin` door, a gap of 0 over area 0 reading 0 (mends the empty body). `over_lever` loses its V/A and 2A/P text. Reversed ends compared as numbers | nothing | SCALAR; announce to MEASUREDOOR and QUAD |
| **2** | One shared reading of `value relation bound`, by the table above, used by the volume door and `decide_assertion`. The band stop carries its cause and recourse. Both design clauses | Ev; unit 1 | SCALAR; `measure.rs` is ATREST's |
| **3** | Clearances read one-sided, with E7's words | Ev; unit 2 | CLEAR |
| **4** | Tests ask `Contains[c, c]`; `volume_holds` loses its `2·K·ε·A` | unit 2 | SCALAR |
| **5** | A document measures a volume, through unit 2's reading | unit 2 | ATREST, TALLY |

If Ev chooses the enclosure alone, unit 1 loses only its new door. The `over_lever` text and the reversed ends stand. I took the program grounds from the program files, not from live lanes.

## 7. What is Ev's

**Question 1.** *A part is over its volume limit by less than you would get from moving its whole surface by ε. Does it meet the limit?* Yes: ours. No: the enclosure alone. The best example is the plate that is 0.9 nm too thick: today its thickness passes, and the rival would fail its volume.

**Question 2, in the same PR.** *Can a part on the allowed side of its limit ever be "too close to call"?* I propose no. For volumes and lengths I think it already follows from `[verdicts]`. For clearances it changes a sentence of E7, so it needs an answer, and Ev should see that the rule covers all three. The best example is a gap whose tolerance runs exactly up to its limit: every member meets it, and today it refuses.

**What would move me.** On question 1: a use where a volume limit is a hard legal line that no tolerance may soften, *and* where typing a stricter limit does not serve. On question 2: a claim where "at the bound" and "inside it" need different answers. Self-intersection is one, and it is already a separate question.

## Final state

A volume is held against a bound by how far the surface must move to reach it. Within ε it is the bound, and `≤`, `≥` and `=` hold. On the allowed side the claim always holds. Past K·ε on the wrong side it fails. Only the sliver between is undecided, and it says why and what to do. Volumes and lengths share one reading of a bound, and clearances follow the same rule. A sign is read off its enclosure alone. An area or a curve's length has no such reading until someone derives one. No clause blesses a mean, and no caller computes ε·A. Confidence: sure of the table and the allowed side, likely on question 1.
