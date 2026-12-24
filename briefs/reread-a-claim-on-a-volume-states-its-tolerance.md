# Re-read: PR 10159, what the fix pass made new

Your review of `2bc0b9ed40f` is adjudicated: section 1's finding is repaired, and a spline face's change is read another way than the one you reviewed, since the old one took 8.4 s on a dome. Read those two as you would a new unit. The rest of the fix pass asks only a look.

- **Frozen head:** `558b9d82c2d11bfa3495570022191eacc732119e`. The author's own work ends at `26395ff8af1`, and the commit after it is a merge with main: `git diff 2bc0b9ed40f 26395ff8af1`, then `git show --remerge-diff 558b9d82c2d`.
- **What was asked:** `briefs/fix-a-claim-on-a-volume-states-its-tolerance.md`, with three changes made since. The bracket is narrowed to an eighth of δ and not a sixteenth. A spline's parts are read off first derivatives alone, and are flat enough at a sine of 0.5, where it was 0.25. Nothing reads coarsely first and finely after.
- **Your rows** go on `scalar/review-volume-tolerance-2`, from the frozen head, pushed. No trailer of any kind on them; the report names no model.

## Claims to falsify

1. **The tolerance told is close to the least, and always enough.** `claim_walk` goes on past the round where the claim is undetermined until the bracket is within δ/8 (`TOLD_WITHIN`), and tells off the narrowest round it reached (`Told`). Told `t`, the claim restated with `t` holds, at `f64` and at `Interval`; with `t − δ/8`, less the slack that `HoldsAt`'s doc states, it does not. Your rod is the first body to try. Then one whose budget ends the sharpening, and `Contains`, whose two ends are told off one bracket.
2. **Once undetermined, a claim stays so or is proved.** A later round that refuses, is poisoned or loses its area's certificate changes nothing (`Told::take`). Is there a poison that ought to be heard there? Can a later round be `Settled` by rounding alone, against what the narrower brackets say?
3. **Where the scalar's sums round, a round is derived again only where it matters** (`looks_at`). Can its shortcut keep a claim open that the derived reading would have settled, or let the walk spend its whole budget on a claim that one derivation would have ended?
4. **The ε offered decides the claim.** `undetermined` reads δ at that ε off the same body, at most twice. Validate the body at the ε offered and restate the claim: is it decided every time? The area used is the one enclosed at the run's own ε: does that matter?
5. **A part's reading holds what it says** (`Parts`, `PartRead`): `S_u` and `S_v` as balls of the ratio vectors, restricted from one span cell's quotients by `cut_pieces`; the parts of a span cover it with no gap; the product ball bounds both the normals' angle and the part's area. Try high weights, knots of full multiplicity, a degree at the ceiling, a chart with a whole side at a pole and one with a crease at a knot.
6. **Nothing in the argument leaned on parts as flat as 0.25.** `leaning`, `over_cosine`, the trims' charge at the steepest part and the ball's cap are read at a sine of 0.5 now. Is any of them a first-order reading that 0.5 takes too far? Count the shell on a chart of your own, at a size where the parts' own terms matter.
7. **δ's looseness is said where the promise is made.** `HoldsAt`'s doc gives two allowances that add: δ/8, and δ itself over what a move does (thousandths on analytic faces, 9% on an imported dome). Are both true, and does the GUIDE, the stub or the refusal's text promise more?
8. **What steers the walk is off the record.** Up to three readings (`probe_reads`, ledger row F63) leave no trace in any instrument, and the readings that settle still leave theirs.
9. **The merge changed no answer.** Main's `ends()` readers stand where `lo()`/`hi()` were read on certified intervals, and two of main's own asks state a tolerance of 0.
10. **Sections 2, 4 and 6 hold as sentences and rows**: the two rows for `1/cos θ` and for the trims redden under their own mutants, and the module says what a move leaves and what a face ends on.

## Running things

As in the common brief. The author's last list is running beside you, so do not repeat it: your own rows, `boundary_move`'s, `settle`'s and the claim's rows are enough. Time one claim on a body with pole rows, in a release build, beside the rest of its walk: the author reports 0.34 to 0.40 s of a claim of 0.7 to 0.8 s on the dome.

Aim for about 45 minutes. Report whole to `@parent`: the verdict on the unit as it stands, the findings with their grade and with DEMONSTRATED or BY-INSPECTION, and which of these claims you did not settle.
