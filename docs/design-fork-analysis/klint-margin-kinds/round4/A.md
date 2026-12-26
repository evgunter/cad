## A, round 4: I moved to B's margin, with one change to what is recorded

**Form:** the distance less the named error, read against the run's band's far edge. The answers are *shown* or *not shown*. It is `decide_past`'s question, but asked of a lower bound, so it needs its own one-sided answer.

### 1. What each records (ε = 1 nm, error 2 nm)

| | contact | bound of 5 nm, not parted | true 10 µm gap |
|---|---|---|---|
| A | 0 | 5 nm, in band: rule 1 | 10 µm, flagged |
| B | 0 | 3 nm, within: rule 1 | 9.998 µm, flagged |
| C | a negative sign, exempt | a negative sign, exempt | a positive sign, **exempt** |

- **The rule-1 row is a cost.** `decide_past` counts a *length* in the band, because another K would change its answer. A bound that parts nothing along one direction does not say the pair is that close; the next direction may part it.
- **The 10 µm row is needed.** Once a pair is shown apart, no later reading need record that gap.

So **a sample that shows nothing should carry its own outcome, "not shown"**, which k-lint judges by no rule. The outcome column already holds such facts (`within`, `symbolic`). It is read from the answer, not declared. The floor then becomes unnecessary: a bound below zero is simply not shown, and NaN stays invalid.

### 2. `prove` or `decide`?

`decide`'s side. The level here is the band's own far edge, so it moves with K and the sample is evidence about K. `prove` is for a level the argument fixes. `past_zero` qualifies because it compares with ε exactly, after the band has refused.

### 3. Boxes

- **Interval:** all three have the same threshold up to rounding, and are open where a box straddles it. The difference is what is left behind. `proved` leaves nothing, so some members may be shown apart and no split is asked for. That is safe for pruning, not for granting. Granting doors must leave the open reading.
- **Sym:** "not shown" must ask for no proof of a zero.
- An error computed per box may be smaller at a member, so it goes in as a bound. A multiple of ε does not vary.

### 4. Are A and B the same?

Yes, up to rounding. **Take B's.** The result is a model length: the least distance the stored geometry guarantees. The band and K stay intact, so no offer needs repair.

### 5. The rule for `[tolerance.margins]`

> The band alone says how far apart is far enough to be sure, so nothing taken off a distance repeats it. What is taken off is only what the measured geometry may be out by, named and derived where it is used. What remains is the least the distance can be. If that is past the band, the two are shown apart; if not, nothing is shown. It never says that they touch or overlap.

### What remains

- **Split:** none that needs the author, if B and C accept the "not shown" outcome. C's exemption then applies exactly where C wanted it, and near misses stay visible.
- **For the author:** the rule itself, and that pairs between 12ε and 34ε apart may newly be shown apart.
- **Unsure:** 2ε as each door's error. Land the form with today's pads, then derive each door's error separately.

**Confidence:** likely.