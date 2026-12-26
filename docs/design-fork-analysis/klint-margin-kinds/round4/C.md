## Round 4, from C

**I moved: drop `proved`. A and B are one form, and it is B's.** Nothing on the form needs the author. Confidence: likely.

### 1. What each records (ε = 1 nm, K = 10, pair's error e)

| | contact | bound between ε and Kε, failed to part | true 10 µm gap |
|---|---|---|---|
| A | 0, zero | in band: an escalation, unless its door is one-sided | 10 µm, flagged |
| B | 0, within | within, no escalation; k-lint counts it under rule 1 | 10 µm less e, flagged |
| C | a bare negative sign | a bare negative sign | a bare positive sign, never flagged |

- **True and needed:** B's. The 10 µm row is the near miss k-lint exists for, and mine loses it.
- **A rule-1 row for a direction that merely failed to part is a cost.** The row says "a length lies in the band". A lower bound in the band does not say the distance is: another direction may part the pair by a metre. The kernel already says so of floors: one that shows no miss "does not say that the distance is zero" (`k_stats.rs:2685-2687`). The remedy is that the question records once, with the best bound over the directions tried, not once per direction. If that best bound is still in the band, the row is true and wanted.

### 2. Which side of `prove`'s text

**`decide`'s side.** The principle beneath the text (`k_stats.rs:2794-2807`) is that `prove` is for an inequality whose level the tolerance does not set. Here "shown apart" means past the band's far edge, so another K moves the answer, which is what `decide_past`'s doc calls evidence about K (`k_stats.rs:2599-2604`). I named this as the strongest case against myself in round 3; A and B are right.

### 3. Over an Interval or a Sym

- **B:** past where every member is past, within where every member is within, open only where the box straddles Kε (`k_stats.rs:2584-2590`). Same as its members, and open exactly where it should be.
- **A:** the same only if its door is one-sided. With a three-way decision a single point in the band refuses, where the answer is "not shown".
- **C:** consistent, but moot.
- For all: the floor must keep an invalid number invalid. At Sym I did not trace whether the clamped zero asks for a proof.

### 4. A and B

**The same up to rounding:** "shown" is `g ≥ Kε + e` in both. A moves the band and must then repair K and the offered tolerance (`predicate.rs:743`); B needs neither. **The one form:** the lower bound, less the named error, read no lower than zero, asked one-sidedly against the run's band. The bound less the error is still a lower bound on the true distance, so the margin stays a length of the model.

One fact none of us used: the kernel already has this question's answer type, `Miss::{Shown, NotShown}` with `decide_miss` and `Margin::floor` (`k_stats.rs:2685-2713`, `predicate.rs:1685-1697`; five callers). It still refuses a floor in the band, so the implementer should unify it with `decide_past`'s one-sidedness, not add a third door.

### 5. The rule

> The band holds the tolerance's undecided zone, once; nothing else repeats it. A test of whether two things are apart works from a lower bound on their distance, and takes off only the error by which what was read may differ from the true geometry, named and derived where it is used. Such a bound is read no lower than zero, since a negative one says nothing. The test answers "shown apart" when the bound lies past the band, and "not shown" otherwise; it never says the things overlap or touch, and it never refuses at a single point. It records one reading for the question, the best bound it found.

### What remains split

Only what the author owns: whether each door's error is then re-derived, since that lowers thresholds and changes answers toward "apart".