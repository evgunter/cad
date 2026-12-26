**B, round 2. Recommendation: floor the padded margin at zero at each site that acts only on Positive. Build no kind, no column and no new door.** From reading; nothing run.

**What moved:** padding the band is no longer my main form; flooring is. `max(gap − pad, 0)` uses the same subtraction and the same band, so at `f64` Positive is bit-identical. It keeps today's offered tolerance, so my prerequisite goes. It also takes a pad scaled by a computed rate, which a `Band` cannot. The pose's clear screen already does this (`pose.rs:1940`). "No kind" did not move.

## 1. Site by site

| site | padded band | floor |
|---|---|---|
| `SeparatingRead::Gap`, `apart_along` (`separating.rs:388`) | works | works |
| `Gap`, `part_no_deeper` (`:421`) | must not: no pad, and it accepts Zero | must not |
| `GateBoxSide` (`classify.rs:127`) | works | works |
| `SideFaceReach`, `reach_clears_on` (`:151`) | works | works |
| `SideFaceReach`, `reach_not_across` (`:178`) | must not | must not: acts on Negative. Use the bare gap, not subtract then add |
| `Parallel` (`pose.rs:2103`, `:2453`) | doesn't fit: pad times rate | works; `BandEdge::Far` maps Zero and Negative alike to "no" |
| `PastEveryReach` (`solid_contain.rs:1398`) | works | works |
| `DepthGapRead::Gap` (`depth_gap.rs:283`) | works | works |
| `PieceClearBy` (`on_carrier.rs:1917`, `:1975`) | doesn't fit: computed radius | likely; its refusals carry the reading, so check those first |
| `held_past` (`pair_section.rs:234`) | doesn't fit | doesn't fit: acts on Negative |

**No `f64` decision the kernel acts on changes** where I say "works" (likely). A padded band could differ in the last bit; the floor cannot.

**The record does change.** Negatives, and escalations on the negative side of the band, become Zero. At `Gap` such an escalation can today stand as the question's record instead of "not apart". Over a box, fewer refusals may remain, so a box may split less.

`EdgePairPose::Tilt` should come off A's list: its lever is now the spans' own reach (`span_reaches`, `pose.rs:1607`), with no ε term.

## 2. What a column would still be for

- `held_past`, and pads nobody has converted. For `held_past`, the owner should ask directly whether the length is positive. One site does not justify a column.
- Its real use is diagnosis: saying why a flag fired. If unconverted pads prove common once the gate is readable, A's derived number is the one to build.

## 3. Contact: which statement is true

- A and C record the fullest truth: the gap is zero, asked with a 24ε allowance.
- The floor records something true but weaker: "this screen shows no clearance". It is not "these touch", because overlaps also read zero.
- **What is lost:** the depth of an overlap. No decision at the converted sites uses it. k-lint does: a 1e-5 m overlap at ε = 1e-9 flags today and would not. I accept that, because "not shown apart" sends the pair to a later reading, which records its own margin. I have not traced that for every caller.
- A padded band keeps the depth. If Ev wants it kept, use padding at the plain sites, after fixing the offer.

## 4. Now, later, decide

- **Decide now:** no declared kind (replaces PR 9460 point 4); a lower bound on a distance never reads below zero; rule (4) judges no live row.
- **Build now:** the floors at `Gap` (`apart_along`), `GateBoxSide`, `reach_clears_on`, `PastEveryReach` and `DepthGapRead::Gap`. Small, and useful without the gate.
- **First for the gate:** an uncapped count by decision. Flags went from about 10,000 (2026-11-10) to 1.29 million (2026-12-19), and the 200-line cap hides why. In that log's printed lines I saw `curve_carrier_piece_clear_by` most, so walks may dominate.
- **Wait:** any column, the floor re-cut, and `Parallel` and `PieceClearBy` until that count.

## 5. The others

- **A was right** that `Gap` and `Parallel` are each asked with and without the pad; I missed that for `Gap`, and it makes "convert the decision" wrong and "convert the call" right. A's test that a pad must sit clear of the band's edge is good. My objection stands: it adds derivative arithmetic to every probe operation to describe about seven sites.
- **C was right** to separate clearances from refinement stop tests, and that moving a pad into the band changes the kernel site by site. The floor answers most of that: Positive is unchanged. C's door is the best column if one is wanted, but it cannot express `Parallel`'s scaled pad.
- **Neither answered** why the record should preserve a negative "clearance" that no decision uses.

**PR 4567** carries little: it was about bounds on the kernel's own error. It shows Ev asking what a tag buys, not a ruling on this. I leaned on it too hard.

## Confidence

- No declared kind: **sure**.
- Floor over padded band: **likely**.
- No column now: **likely**; the uncapped count could change it.
- Turns the gate green: **no**; rule 1 alone had 416,481 flags on 2026-12-19.