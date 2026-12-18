# Corner fork, round 3, designer B

You are designer B. Keep the labels A and B, and name no model. Your round-2 report reached the orchestrator. The other designer's round-2 report follows below, whole.

## Where the two round-2 reports stand

- **At a corner: agreed.** Both reports now recommend keeping the joint's one enclosure (PR 7991, PR 8821), read three ways against a cell's side (certainly before, certainly past, holds), with "holds" read as at the side. The meet is withdrawn, and so is any change to that ratified text.
- **Two types: agreed.** An enclosure of one value may be read as "at the side"; a hull of many values (a posed line, a joint at a pole) may not.
- **Whole turns: the two of you crossed.** A withdrew the turn count and took B's enclosed sum read three ways. B took A's turn count as the representation, with the enclosed sum formed at one door and only for a comparison across counts, read three ways.

## Answer, briefly

1. **Whole turns, on the final state.** Is a value moved by whole turns represented as (count, stored value), or as the enclosure of their sum? Both of you agree a comparison across counts needs the three-way read. So say what each form makes unrepresentable that should be, and what it leaves possible that should not be. Then give your recommendation and your confidence. The other's points to answer are: the window's end as its start with count one more, by identity, against by rounding; exact comparison within one count; and whether the count is "a type that removes no comparison".
2. **The width of a joint's enclosure.** A says the "holds" reading at a joint concedes the joint concession's bound (up to `2.5e-14` at the vase's rim, `4ε` over the chart's speed near a pole), not only a rounding, and that the module doc and the "Float rounding" sentence should say so. B's table already lists the joint's `4ε` under both forms. Do you agree to A's added words, "the enclosure's width is what it holds: a rounding, or at a joint the joint concession's bound"? If not, give your wording.
3. **The meridian stored as two values** (`…8966` and `…8972`). Both of you say the body embeds under the three-way read with no change to minting. Should "one value per line at rest" be filed as its own row? If so, say whether it would refuse geometry someone is likely to write naturally. B asks whether `…8972` comes from a separate mint of one line. If you can say from what you have already run, say so; otherwise mark it unchecked.
4. **The one sentence for "Float rounding"**, as you would have it go to Ev, stated as the principle first, with each detail marked as today's means.

Reply by message, under the same two headings as before ("For Ev", "For the orchestrator"). New measurement is not required; if you run any, say what and where.

---

# The other designer's round-2 report (A)

# Corner fork, round 2, designer A

## For Ev

**I move to B on both points.** The general form is B's rule. A chart value held as an enclosure meets a cell's exact side three ways: certainly before it, certainly past it, or holding it. "Holding" reads as equality, and only an enclosure of one value may be read that way. B built the rule, and it measures better than my two rules, neither of which I built whole. I withdraw R1 (whole turns as a turn count) as the recommendation. I withdraw R2 (the meet at a corner) as a change to ratified text. Neither is needed, and R2 would reverse PR 7991 and PR 8821's text for nothing the rule does not already give. Confidence: likely.

### 1. What moves me, and what does not

- **Moves me: B's diagnosis explains my own measurements better than mine did.**
  - On the bar, my logs showed the line `u = π` moved a turn on as `[9.42477796076938, 9.424777960769381]`, cut at its low bound. They showed the range `(0, π)` moved two turns ending at `9.424777960769381`, one ulp into the cell.
  - I read that as the cost of adding the turns. B reads it as an enclosure flattened to its outward bound before it met the side.
  - Under B's rule both enclosures *hold* the cell's side `9.42477796076938`. The line is that side, and the range ends at it. Both disagreements close with no change of representation.
  - The same holds for the notched donut's reach: the joint's enclosure `[…8963, …]` holds the side.
  - B measured all eight bodies embedding at `f64`, `sweep`'s fast set unchanged, and two pinned `Interval` refusals embedding. That is a built prototype of the whole answer. Mine were partial probes, and one of them (`PT`) is unsound at `Interval`.
- **Moves me: an exact turn count still needs B's comparison.**
  - A stored value near a chart's seam is an enclosure that can straddle it. B's cut-rod end `[−8.9e-16, 1.8e-15]` is an example.
  - Such a value has no single turn count without rounding or splitting. So R1 would still compare enclosures three ways at the seam.
  - B's rule is the general form. A turn count would at most be a convenience over it, and none is needed: B's form reads the window's overhang as a touch, by construction.
- **Does not move me: one claim of B's is too strong.** B says a joint's enclosure is an enclosure of one value, a rounding wide. It is not always a rounding wide.
  - At a corner it hulls the meet with the images' mapped ends. Those can be `2.5e-14` apart: the vase's rim row against the seam's joint, PR 8821.
  - Near a pole or an apex they can be `4ε` over the chart's speed apart.
  - So "holds is equality" there grants the joint concession at a cell's side, not only rounding. It is sound, being the same concession `run_on` and PR 8821's extension of a short end to the meet already rest on. But the module doc must list it under the joint concession, not as a rounding.
  - This sharpens B's two-types point rather than refuting it. The equality reading is a property of the type, and the type's doc says what width it may carry.

### 2. Is my first argument answered?

- **R2 (the meet): answered.** I argued that a corner has two readings, the held line for the touch and the joint's hull for the reach.
  - B shows the hull contains the held value, so there is still one reading, and the disagreement came from flattening it.
  - Under the three-way reading, the meet and the enclosure decide the same at every cell I traced. The meet would buy only a point-valued corner at `f64`, and it reverses Ev-approved text. Withdrawn.
  - The one thing R2 had that the enclosure lacks: at `f64` the meet is a point, so no corner coordinate has a width of the joint concession's size. That is the width caveat above, and it is handled by stating it.
- **R1 (the turn count): answered.** It loses on the seam-straddling enclosure, and on generality. Withdrawn.
  - What survives is a remark, not a recommendation. A grid that cuts on stored values would avoid the ulp-wide cells B lists as "unsure". Those come from halving the canonical window at `π⁺`, one ulp off `π`.
- **Premise corrections that still stand, and that B agrees with:**
  - two of the class-1 bodies no longer refuse;
  - class 2 comes from `full_turn`, not `turn_from`;
  - the cone wedge holds on main.

### 3. The two splits, on the final state

- **At a corner: the joint's one enclosure, read three ways.**
  - Both forms are sound on the joint concession.
  - The enclosure keeps one representation for every joint: corners, cuts, and joints of images on no coordinate line. My R2 would have split joints into "meet on held axes, hull on free axes", which is two rules where one serves.
  - The wrong reading B's form makes unrepresentable is the flattening itself: a span is one type with enclosed ends and two readings, certain and possible, and no outward `f64` pair exists to slack.
  - What B's form leaves possible that should not be: an enclosure of many values read by equality. Examples are a posed line, or a joint at a pole whose azimuth is every value. The fix is B's own: two types, with equality offered only on the one-value type.
  - The meet leaves possible something it should not either: a mapped end that runs truly past its corner by more than rounding is silently cut to the meet.
- **Whole turns: the moved value's enclosure, read three ways.**
  - Both forms are sound at `f64`. The turn count is not sound alone at the seam, because there the enclosure straddles a deck boundary.
  - B's form leaves the overhang representable but read as a touch. That is correct: the overhang *is* the window's start again, within the enclosure.
  - The turn count would make the overhang unrepresentable only for stored values well inside a turn, and still needs the three-way read elsewhere. So it adds a type without removing the comparison.

### 4. The four things only one of us measured

- **The meridian stored as two lines three ulps apart** (mine; held at `π/2 = 1.5707963267948966` and at `1.5707963267948972`).
  - B measured the notched donut embedding at `f64` under the rule, so it does not block this fork.
  - The two values are still one geometric line read twice: a body fact, PR 7991's unbuilt "one value per line". It is worth filing (P3) as its own row, but not in this unit.
  - I did not trace why B's rule passes that cell where my exact `inward` did not. My guess is that the three-way touch changes where the walk cuts. That guess is unchecked.
- **`full_turn`'s guard below 0:** both of us measured it. Start the canonical turn at `0`, and keep the end as the start moved a turn's enclosure on. Agreed.
- **`face_extent`'s outward ends** (B's): agreed. The final state carries the extent's ends as enclosures (`clearance::extent_of`, `face_extent`, `Sheet::Copy`). B's prototype stand-in, which matches bounds against lines and joints, must not be what lands.
- **The two `Interval` refusals that embed under the three-way read:**
  - my R2 probe alone flipped the notched donut's;
  - B's rule flips both the notched donut's and the bar mirrored's.

  The rule meets both. Both pins and their tracker rows are restated in that unit.

### Ratified text

- No reversal is needed: PR 7991 and PR 8821's enclosure stays.
- B's one added sentence for "Float rounding" (an enclosure of one value met with an exact value, read three ways, holding read as equality) is binding text, so it goes to Ev. I would add to it: *the enclosure's width is what it holds: a rounding, or at a joint the joint concession's bound*. That says what equality concedes. I did not check the provenance of "Float rounding" beyond the brief.

## For the orchestrator

- **Reconciled position:** B's rule, with three refinements:
  1. two types, one-value versus hull-of-many, and equality offered only on the first;
  2. the joint enclosure's width documented as the joint concession;
  3. the extent's ends carried as enclosures.

  Window start at `0`. R1 and R2 withdrawn.
- **Still unmeasured by either of us:**
  - ε 1e-6 and 1e-12;
  - `topo` unit rows, `editor-core` and `step-import`;
  - the posed sphere readings;
  - the later `Interval` poses past each row's first pin;
  - whether ulp-wide cells always certify.
- **To file:** the one-line-two-values residual, P3, citing PR 7991's run rule.
- **No new measurement this round:** my probes are in `probe.diff` in my container if wanted.
