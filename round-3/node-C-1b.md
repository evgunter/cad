# Designer C: addendum on your two measurements

My report was sent before I read either message. **The recommendation stands, and both measurements support it.** One part of the argument is now sharper.

**1. The sign fork at 1e-9.** This agrees with §1 of my report, where I found the same fork at 1e-12 by moving the partner's radius instead of the wall. At 1e-9 my prototype certifies the cylinder at slopes 2e-2 and 0.2 with the radius off by 0, ±0.001, ±0.5 and ±0.9 ε, and refuses at ±1.5 ε (limb 1, in band). So the fork is gone at both tolerances. I moved the partner's radius, not your wall by c; I expect the same result for yours but have not run it.

**2. Klein's own row.** I had not extracted that edge's residuals and said so. Your table fills the gap and puts klein in the same class as my unmoved cylinder: C2's claim is true of the stored data, and the code still refuses. That separates two things my rule does:

- **On klein it only makes the quotient well-posed.** φ(n) is 7e-33 m, so subtracting it moves the partner by nothing measurable, and the claim lost in §4 is empty there. What changes the verdict is that the numerator's coefficient at the node is exactly zero, so its rounding shrinks with the slope. This is Ev's stated preference (PR 9892).
- **On turned or offset pairs it also concedes something:** the stored section may stand φ(n) over the slope away from the row, along the wall.

**Can the first be had without the second?** I don't see how in `f64`. The code sees φ(n) only as a small number or a narrow enclosure, so putting exactly zero there is already the step "decided Zero, therefore zero". Limiting that to klein's case would mean telling a rounding-sized φ(n) from, say, 1e-3 ε, which is a threshold on rounding that `[simple.conditioned]` rules out. I have reasoned this, not tested it.

**For the `[ev]` PR,** I would lead with klein: the claim is true there, and the kernel refuses because it divides two numbers that vanish together. The concession is then the consequence of applying one rule to offset pairs as well, bounded by |φ(n)| ≤ ε and one constant per node.

**Changes to my report:** in §3, replace "What is left of the residual is proportional to d" with "What is left is at most proportional to d". In §8, the slope and residuals in klein's edge move from inferred to measured, by you. My proposed text for C2 is unchanged.
