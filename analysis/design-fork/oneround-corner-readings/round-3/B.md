# Corner fork, round 3, designer B

No new measurement this round.

## For Ev

### 1. Whole turns

**Recommendation: the rule lands over the enclosed sum, which is what was measured; the turn count is the better final state and is filed as its own row. It is not a question for Ev** (no ratified text names either form, and the count can be layered on later without changing any reading). Confidence: that the enclosed sum is sound and sufficient, sure (measured on all eight bodies). That the count is the better final state, likely, and unmeasured by either of us.

| | (count, stored value) | enclosure of the sum |
|---|---|---|
| Makes unrepresentable | a second computation of one moved value; a window whose end is other than its start one count on; a reading that differs between two copies of the same geometry | nothing beyond what the three-way read already gives |
| Leaves possible that should not be | nothing I can name, once a comparison across counts is the three-way read | two stored values an ulp or two apart are distinct where they are stored and "the same" once both are moved a turn, because the sum's width covers the gap |

On A's three points:

- **The window's end by identity, against by rounding.** A small gain. Under the sum the next copy's start holds the window's end because both come from one door and one stored start; that is true, and it is a property of the arithmetic. Under the count it is true by what the window is.
- **Exact comparison within one count.** This is the gain that matters. Under the sum, how a line reads against a cell's side depends on which copy the cell is in: the meridian's two stored values `…8966` and `…8972` are three ulps apart in place, and both hold one side once moved a turn (each sum is wider than their gap). The geometry is the same in both copies, so the reading should be (`[intrinsic.contingent]`: nothing is decided on the frame something was computed in). Under the count, a cut at a line is that line's own position, and a second line on the same count compares with it exactly, in every copy.
- **"A type that removes no comparison."** Half right. It removes no *door*: a comparison across counts is still the three-way read. It does remove *width* from every comparison within a count, and that changes answers, as above.

A's reason for withdrawing does not hold as stated. A says a stored value near the seam straddles a deck boundary and so has no single count. But the count is not derived from the value; it is which copy the value is placed on, a choice the chart already makes (`turns_toward`). The cut rod's end is count −1 with the stored enclosure `[…586, …588]`, and nothing is split.

What the count costs is real and is why I do not recommend building it in this unit: a cell's side becomes a position, and a free cut between two counts needs a stated representation. That is a change to the walk, with no body that needs it today.

### 2. The width of a joint's enclosure

**Agreed in substance, and A is right that my first report understated it.** What "holds" concedes is the enclosure's own width, and at a joint that width is the joint concession's bound, not a rounding.

I would split A's words across two homes, because "Float rounding" is `geom-core`'s page and a joint is one module's detail:
- in "Float rounding": *what the reading concedes is the enclosure's width, whatever that enclosure bounds* (the sentence in 4 below);
- in the `injective.rs` module doc, under the joint concession: *an edge's end is read as its joint's enclosure, so at a cell's side the reach and the cover concede the joint's bound, `4ε` in metres, which near a pole or an apex is a large chart distance.*

### 3. The meridian stored as two values

- **File it, P3, as a question and not as a fix:** "is one value per line at rest needed by any reader?" The chart does not need it: PR 7991's run rule already reads a run of rows on one line as one enclosure, and under the three-way read the body embeds.
- **As a refusal it would refuse natural geometry.** Tier 3 refusing adjacent rows of one line whose values differ would refuse the notched half donut itself, a notch cut on a meridian. So if it is ever built it is a minting change (a run's line placed once), never a refusal, and Ev's condition would send a refusal to Ev.
- **Where `…8972` is minted: unchecked.** Nothing I ran shows it. At `Interval` I saw that meridian held as one enclosure `[…8957, …8974]`, which contains both values and says nothing about how many mints made it.

### 4. The sentence for "Float rounding"

> **An enclosure of one value, met with an exact value, is read three ways: certainly below it, certainly above it, or holding it. Where it holds the value the two are read as the same, and what that concedes is the enclosure's width, whatever that enclosure bounds; no site adds to it or stands a count of roundings in its place. A hull of many values is not an enclosure of one, and is never read as the same as a value it holds.** Today's means: the injective chart reads a boundary line, an edge's end and the end of a face's extent against a walk cell's side this way, each kept as an enclosure up to the comparison; and the two kinds are two types, so that only the first offers the reading.

## For the orchestrator

- **Reconciled position as I read it:** the three-way rule; two types; the joint's width stated as the joint concession; the extent's ends carried as enclosures; the canonical turn starting at `0`; the meet withdrawn. On turns: land the enclosed sum, file the count.
- **Rows to file:** (a) the turn count as the representation of a moved value, with the copy-dependence above as its evidence, design, P3; (b) one value per line at rest, as a question, P3, citing PR 7991's run rule; it is the same family as (a).
- **A check worth one run before the `[ev]` PR, if you want (a) to be more than argument:** the notched half donut with its face's window a turn away from its stored values, at `f64`. If the two meridian values read as one there and as two in place, the copy-dependence is shown on a body. I have not run it.
- **Still unmeasured by either of us:** ε 1e-6 and 1e-12; `topo`'s unit rows, `editor-core`, `step-import`; the posed sphere readings; the `Interval` poses past each row's first pin; whether ulp-wide cells always certify; where `…8972` is minted.
- **Confidence:** the rule, likely. The enclosed sum as sufficient, sure. The count as the better final state, likely. The wording in 2 and 4, likely. That a one-value-per-line refusal would hit natural geometry, sure (the notched half donut is the case).
