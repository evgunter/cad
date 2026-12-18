# Corner fork, round 3, designer A

You are designer A. Keep the labels A and B, and name no model. Your round-2 report reached the orchestrator. The other designer's round-2 report follows below, whole.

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

# The other designer's round-2 report (B)

# Corner fork, round 2, designer B

## For Ev

**Where I now stand (likely).** The rule I recommended stands, and I take one thing from A.

- **The rule, unchanged:** a chart value held as an enclosure is compared with a cell's side three ways (certainly before, certainly past, or the enclosure holds the side), and "holds" is read as *at the side*. No reading holds a slack.
- **Taken from A:** a value moved by whole turns is held as a turn count and the stored value, not as their enclosed sum. The sum is formed at one door, only when two positions on different counts are compared, and that comparison is the same three-way reading.
- **Not taken from A:** reading a corner as the meet of the two held lines in place of the joint's enclosure.

So the two reports are not rivals on turns: A's representation says what a moved value *is*, and my rule says how any enclosure *is read* against a side. On corners they are rivals, and I hold.

### 1. What moves me, and what does not

**Moves me: the turn count (A's R1), as a representation.** A's argument is that a line placed a turn on, a copy of the extent, and the window's end are each a stored number and a whole count, and that summing `x + 2πk` in several places makes several computations of one value. That is `[one-way.readings]`, and it is right independent of my rule. Two things it does better than my first report:
- The window's end *is* its start one turn on, by identity. In my report the next copy's start "holds" the window's end by how `turn_from` rounds. Identity is the stronger statement: there is no enclosure there to mis-read.
- Two values moved by the same count compare exactly, with no width. In my report every moved value has width at `f64`.

**Does not move me: that the turn count removes the three-way reading.** A writes that positions "compare exactly (by `x` within one count, by count across counts)". The second half does not hold. Counts do not cut the axis into ordered blocks, because stored values are not confined to one half-open turn: a row stored at `−π` with count 1 and a cut at `π` with count 0 are `2.4e-16` apart over the reals (twice the rounding of `π`), and which is larger is decided by the sum. So a comparison across counts is an enclosure met with a side, and it has a "holds" case. Read exactly instead, it would decide on how `f64` rounds `π`, which `[intrinsic.contingent]` rules out. A's own probe for R1 (`PT`, the sum as one `f64`) is unsound at `Interval` by A's account, and R1 was not built, so A has no measurement at `Interval` with the slacks exact on the bar.

**Does not move me: the meet in place of the joint's enclosure (A's R2).** Three reasons, the third measured by A.
- It needs the three-way reading anyway. At `Interval` the meet is two enclosures, and A's `Interval` result for the notched half donut under R2 was taken with the slacks kept. On an axis no line holds, R2 keeps the hull, which still has to be read against a side.
- It gives an edge two extents. An edge's chart range would stop at the meet while its chart curve, read over its own span, runs to the image's end. The enclosure holds both, which is why PR 8821 built it.
- It discards the datum that covers the notched half donut. A found one meridian stored as two lines, `…8966` and `…8972`, and under R2 the cover fails there: the edge's end is the meet `…8972`, three ulps past the cell's side `…8966`. A needs a third rule for it (one value per line at rest, tier 3 refusing rows that differ), which is a minting change and possibly a new refusing class on natural geometry. Under my rule the same body embeds at `f64` with every slack deleted and no third rule (measured in round 1, run again now). By A's numbers the joint's enclosure there runs from the image's own end `…8963` to the meet `…8972`, so it holds the side `…8966` and the edge covers from it. I did not trace that cell at `f64`; likely.

**Agreed with A, and it corrects the brief:** the bar's red readings are turn-moved values, not corners; class 2 sits on the canonical turn at both its ends; the coaxial seam, the vertex on the box face and the cone wedge no longer refuse on main with the slacks exact. (I had only re-run the first and the last; A's run of the vertex on the box face adds the third.)

### 2. Is my first argument answered?

Not answered; one part is improved on, and I withdraw that part.

- **Withdrawn:** rule 4's wording that the window's end is "the far bound of the start moved a turn's enclosure on", held by the next copy's start by construction. A's form is better: the end is the start with count one more.
- **Standing:** A dismisses a three-valued overlap in one sentence: "the ambiguous case sits at the window's end at every depth, so it still needs a rule, and the rule is a slack." The rule is "holds means at the side". It holds no constant: what it grants is the enclosure's own width, which "Float rounding" names as the bound. A does not address that, and A's "touch reads the joint enclosure" alternative is not my proposal (the touch reads the line; only the reach and the cover read the joint).
- **Standing:** the measurement. With every slack in the brief deleted, all eight bodies embed at `f64`, `sweep`'s fast set passes whole, and both pinned `Interval` refusals embed. A's table has the notched half donut still refusing at `f64` under R1 and R2 together.

### 3. The two splits, on the final state

**At a corner: the joint's one enclosure, read three ways.**

| | The meet (A) | The enclosure, three ways (B) |
|---|---|---|
| What a corner's end is at `f64` | a point, where both lines are single values | an enclosure a few ulps wide |
| Regimes | two: a held coordinate reads the line, a free one reads the hull | one |
| A line stored as two values | fails; needs one value per line at rest | read as the run's one enclosure |
| At `Interval` | still needs a rule for an enclosure against a side | the same rule |
| Ratified text | reverses the README's joint row (PR 7991, PR 8821) | keeps it |
| Concession | the joint's `4ε` | the joint's `4ε` |

- *What the meet makes unrepresentable:* an end read wider than its line. That is a real gain in sharpness: where an image stops well short of its corner, my reading puts every cell with a side inside the enclosure "at the corner", and the meet does not.
- *What the meet leaves possible that should not be:* two extents for one edge (range and curve), and a held line that is two numbers read as one. The second is not hypothetical; A measured it.
- *What the enclosure leaves possible that should not be:* the wide "at" pose just named, bounded by the joint concession; and an `Interval` that is a hull of many values (a posed line, a joint at a pole) being read as one value. My first report asks for those as two types.

Both are sound on the same bound, so sharpness is the meet's only advantage, and it costs a second regime, a third rule and a reversal. I lean to the enclosure. The meet could later replace what the enclosure *contains* without touching how it is *read*, so this choice is the easier one to revisit.

**Whole turns: a turn count with a stored value, compared across counts by an enclosure read three ways.**

- *What the count makes unrepresentable:* a second computation of one moved value; a window whose end overlaps its start; a guard below `0`.
- *What the count alone leaves possible that should not be:* an exact verdict between two positions on different counts that differ by less than the rounding of `π`.
- *What the enclosed sum alone (my first report) leaves possible that should not be:* width on every moved value, and so a free cut that lands within an ulp of a moved line being read as at it.

Together neither gap remains. A's exact count is the representation; the three-way reading is its cross-count comparison.

### 4. How the recommendation meets each finding

- **The meridian stored as two lines three ulps apart (A).** Read as one enclosure: the run's hull of its members' stated lines, and at a corner the joint's enclosure, each met with the side three ways. The body embeds at both scalars with no change to minting. One value per line at rest may still be worth having, but nothing here depends on it.
- **`full_turn`'s guard below `0` (both).** Gone. Under the turn count the window is half-open and the guard has no spelling.
- **`face_extent`'s outward ends (B).** The extent's ends are positions: a count and an enclosure of the stored value. Where the end is a line or a corner that is the line's value; where it is an evaluated box (a curved row) it is that box's bound as an enclosure. A's rules reach the corner case through the meet but say nothing for an evaluated end.
- **The two `Interval` refusals that embed (B; A saw the first under the meet with slacks kept).** Both embed under the three-way reading with every slack deleted. The pins and the two tracker rows they cite are re-stated in the unit that lands it.

## For the orchestrator

- **Measured this round** (main `71ff35a37`, my round-1 prototype re-applied, tree reverted after): the notched half donut row again passes its `f64` part and stops at its `Interval` pin, which reads `Embedded`. At `Interval` the meridian there is held as `[…8957, …8974]`, and main's slack reading and the three-way reading differ on it 155 times in the first 300 logged, each time with the enclosure holding the cell's side and main reading the line as cutting the cell.
- **Not built by either of us:** the turn count. My prototype sums enclosed turns. So "the count plus the three-way reading" is argued, not measured; what is measured is the three-way reading over enclosed sums, which is the weaker of the two forms and already holds all eight bodies.
- **Not checked, as before:** ε 1e-6 and 1e-12, the other crates' suites, `topo`'s unit rows, the posed sphere readings, and whether ulp-wide rectangles always certify.
- **A claim of A's I could not check:** that the second meridian value `…8972` comes from a separate mint of one line. If it does not, "one value per line at rest" is the wrong fix for it in any case.
- **For the `[ev]` PR:** one question may be enough. The three-way reading is the rule; the turn count is agreed by both reports; the only split left is whether a corner's end is the joint's enclosure or the meet, and only the meet changes ratified text.
- **Confidence:** the three-way rule, likely. The turn count as representation, likely. That cross-count comparison needs an enclosure, sure. Keeping the joint's enclosure over the meet, likely. The mechanism by which the notched half donut covers at `f64`, likely (not traced).
