## For Ev

**Recommendation (likely): keep the exact arm, and state it as the rule rather than as a special case.**

Terms used below:
- **Polar step:** `M − ½·M·(MᵀM − I)`, the formula that re-squares a product's three axes to within about a roundoff of the rotation they mean.
- **Written turn:** a turn whose nine entries are each exactly 0 or ±1. This covers the identity, so every pure translation, and the quarter and half turns about the axes.

**The rule.** The polar step re-squares the rounding that a product's own arithmetic introduced, and nothing else.
- A product one of whose factors is a written turn introduces no rounding into the axes. Each entry of the product is an entry of the other factor, signed. So nothing is owed, and the product is stored as computed.
- The arm is selected by an exact read of that factor's entries. This is a derivation from what is stored, not a measurement, and it compares nothing against a rounding size.
- Every other product takes one polar step, unconditionally.

**1. What moved me, and whether my argument is answered.**
- My round-2 ground was that an exact frame is a fixed point of the step, so `compose` need know nothing of a factor's form. That is answered, and it was wrong.
- It is true of the exact frame alone, and false of its product with a general frame. That product is the general frame bit for bit, and the general frame is not a fixed point.
- One of the other reports measured this on the crate: translating a general frame and then stepping moves a last place of its axes in 97% of frames. The step also moves its own output in 86% of products.
- My own model had shown the same non-idempotence (87%). I drew the wrong conclusion from it.
- I also drop my claim that "no form-tracking is needed". Form-reading is needed. The open question was only whether it is a stored tag or a read of the entries.
- It should be a read: the entries are the one source of truth.
- A tag set by each mint would be a second record of the same fact, kept in step by hand.
- Nothing else in the other reports changes my final state. They agree on the other four points, and so do I.

**2. What a pure translation does to a general frame's stored axes: nothing.**
- The axes are bit-identical after it. Only the origin moves, by one rounded addition.
- The same holds under a quarter or half turn about an axis: the axes are permuted and signed, with no new rounding.
- **What reads the difference: no production reader I can name.**
- Neither my search nor the other reports' search found a non-test reader that compares frame axes by bits.
- The bit-exact reads found in production (`sweep::skin`'s still-step test, and `topo::injective`'s `stated_parallel`) are on line directions.
- The editor's documented bit claim (the identity fast path in `placement.rs`, behind D-4's bit-level volume identity) holds through `Frame::compose`. I found no production caller of that function; there the identity is marked, not composed.
- So the arm does not rest on a reader that breaks. It rests on the rule: a move that turns nothing has added no rounding to re-square. Without the arm, translating a solid would rewrite the last place of every tilted face's axes while no rotation happened.
- Not checked: whether a line's direction is ever compared by bits with a frame's `w` that was carried by the same move. If one is, that is the reader. (unsure)

**3. Is there a different question underneath?** Yes. The question asked is "how does `compose` know a factor's form?" The question underneath is "what is the step owed to?"

| Rule | What it means | What it gives |
|---|---|---|
| Owed to a product, as an operation | Every product is stepped | No reads at all, but a translation rewrites axes, and the result depends on how the caller spelled the move |
| Owed to the rounding a product introduced | Stepped where the product rounded the axes | The exact arm is not a special case but the rule's own statement |

- **My answer: it is owed to the rounding the product introduced.** (likely)
- **What follows from it:**
- The mints that touch only the origin (`translated`, `standing_at`) and the signed permutations (`with_signed_axes`) are already instances of the rule.
- A caller that knows statically that its factor is a translation should use `translated`. That is the commonest case, and it needs no read.
- `compose` reads the entries only when a factor's form is not known until run time (placements chained in `Framed`, mate poses).
- At an enclosure scalar, every product is kept as computed. The step there is not owed: the enclosure already contains the product of the rotations.
- **The defensible alternative** is to step every product, with no read. It costs a last place per move and is reversible either way. I lean against it, because it makes stored axes depend on whether a move was spelled as `compose` or as `translated`. Two spellings of one move should not give two values.

**Final state on this point:**
- At a point scalar, `compose`, `carried_by`, `spun_about`, `spun_onto` and `turned_onto` take one polar step, except where a factor is a written turn, read exactly off its entries. There the product is kept.
- `translated`, `standing_at` and `with_signed_axes` never step.
- Products at an enclosure scalar are kept.
- Nothing is measured, charged or poisoned.

**Ratified text:** none beyond what the other four points already change.
- The module docs of `compose` change from "`Affine3`'s product bit for bit within its charge" to the rule above. That is agent text.
- "Float rounding" and `[simple.conditioned]` are met as written.

**Confidence:**
- That the step is owed to the rounding introduced: likely.
- That a translation leaves the axes bit-identical under the arm: sure, measured by the other report on the crate.
- That no production reader needs those bits: likely, by search only.

## For the orchestrator

- **No new measurement.** I relied on the other report's crate figures:
- translate-then-step moves 97% of frames under the polar step and 99% under Gram–Schmidt;
- the step moves its own output in 86%;
- a quarter turn about z is kept exactly.

They agree with my round-2 model (87% non-idempotent). No worktree was made, and `/home/user/cad` is untouched.
- **A correction to my round 2:** the line "a product of exact factors is exact, so `compose` needs no way to know a factor's form" confused the factor with the product. It is withdrawn.
- **For the build lane:**
- Write the exact read once, as a predicate on a motion's nine linear entries: each is `0.0`, `-0.0`, `1.0` or `-1.0`.
- On that arm the product of a written turn and a general frame keeps every bit, except that a signed zero can change sign through `x + 0·y`. Decide whether the arm should be spelled as a signed permutation of columns rather than through `Mat3`'s product. I lean to the permutation, which is exact including signed zeros.
- Prefer `translated` at the call sites that build `translation(shift).compose(m)`, such as the mate solve's `settle`.
- Unchecked: whether any reader compares a line's direction with a frame's `w` by bits after the same move. Include it in the bit-reader trace the other reports already list.
- The question underneath, "what is the step owed to", also applies to the `UnitVec3::measured` family on the off-question row: re-normalise what an image's arithmetic rounded, not every image.
