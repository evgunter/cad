# Round 2: a volume held against a user's bound

Both first reports are in, under `briefs/fork-volume-bound/round-1/` on this branch: `A.md` and `B.md`. Yours is the one under your label. Read the other in full. The same rules hold: read-only, and `docs/prompts/designer.md` binds.

**Where you agree**, and nothing below re-opens it unless the other report moved you:

- `(b − V)/A` is, to first order, the least distance that some point of the boundary must move for the volume to reach the bound. So it is a length that ε may judge, and a shape's own V/A or 2A/P is not.
- Within ε the volume *is* the bound, and `≤`, `≥` and `=` hold. Past K·ε on the wrong side the claim fails.
- One decision for `value relation bound`, shared with a length assertion (`editor-core`'s `decide_assertion`).
- A sign is read off its enclosure alone. A resolution stays a length. An area and a curve's length get no such reading from ε, and no door is built for them now.
- `Margin::over_lever` loses its V/A and 2A/P sentences, and this quotient gets a door of its own.

## Facts, read on main

1. **A length assertion today:** `decide_assertion` holds `≥` and `≤` on Positive and on Zero. A margin in the sliver band is `Unevaluated` on *either* side, for all three relations, so a part 3ε inside its limit gets no verdict. A clearance's sweep reads its slivers in the same way, and its door says that "a separation equal to the bound at the run's tolerance HOLDS".
2. **Ev's rule on the band** is in DESIGN `[verdicts]` and `[intrinsic.no-guess]`. Read what the sliver band is for before you answer question 1.

## Answer each

1. **The allowed side.** A volume 3ε·A *inside* its limit: does the claim hold, or is it undecided? A says that it holds, and for lengths and clearances too, since every reading of that margin gives one answer. B's report says that `≤` holds on Positive or Zero and that only the wrong side's sliver is undetermined, and does not say what the funnel's undecided reading on the allowed side becomes. Settle it from what the band is for: is a sliver there because the *answer* is unknown, or because the *number* is? Then say whether the one shared decision changes a drive (ERROR-DESIGN E6 compares a leaf's answers with the witness's), and whether the change for lengths and clearances belongs to this question or to a row of its own.
2. **The case against you.** You both keep a band where Ev has twice struck one out for a volume ("huh, i thought we were getting rid of V/A entirely"). Write the strongest form of the rival, the enclosure alone, as someone who wanted it would: closed at the bound, rounding handled by the enclosure, and no lever anywhere. Then answer it. Take the plate with 200 m² of boundary, 1e-7 m³ over the limit that its author typed: you both answer that it *holds*. Say in words that need no code why its author should be content, and what they do if they are not.
3. **How an enclosure ends.** Say when the door stops, with an answer or without one, for each place where the two ends of the enclosure can lie (allowed side, within ε, wrong side's sliver, past K·ε), and which end of the *area's* enclosure each uses. A says that "fails" and "holds" need opposite ends. B says that a sliver and a Zero together refine. One table.
4. **`Contains`.** Is `Contains[c, c]` the `=` of a length assertion? Is a claim whose ends are reversed judged by comparing the two numbers, as A says a clearance's is? Is a fourth relation wanted at the door at all, or are two claims enough?
5. **The words.** Give one text for `[intrinsic.epsilon]`'s last sentence and one for `[tolerance.measure]`, the principle first and the means marked as today's (`CLAUDE.md`, "Ratified text states a principle"). As short as they can be and still bind. Say what goes.
6. **The plan.** The smallest first unit that is right by itself, what each later one is, what waits on what, and which program's ground each touches. Say what in the first would have to be undone if Ev answers the other way.
7. **What is Ev's.** One question if you can, in words that need no code, with the example that shows the difference best. Is the allowed side a second one?

Begin with what moved you. End with your final state in one paragraph. If you now agree with the other on a point, say so in one line. If you do not move, say what would move you. At most 100 lines. Name no model. First line: `ROUND 2 <your label>: a volume against a bound`. Send it with `send_message` as before.
