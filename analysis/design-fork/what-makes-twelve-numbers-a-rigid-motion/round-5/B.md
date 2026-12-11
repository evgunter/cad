## For Ev

**Recommendation (likely): one rule, the polar step, for every product at a point scalar.** The polar step is `M − ½·M·(MᵀM − I)`: it re-squares a frame's three stored axes to within about a roundoff of the rotation they mean, without changing that rotation. Its scope:
- It applies to a carrier's frame moved by a motion (`carried_by`), to a product of two motions (`compose`), and to the spin mints.
- The exact arm stays: a product with a factor whose entries are each exactly 0 or ±1 is stored as computed.
- At an enclosure scalar every product is kept as computed.

**The rule is coupled to the frame's meaning, and that is the real decision.** The settled meaning is "a frame means the rotation nearest its three axes". Squaring about `w` (keep the third axis, rebuild the other two square to it) is the right rule only under a different meaning, "the axis is `w`; the other two only fix the seam". Each rule keeps its own meaning and moves the other one. Squaring about `w` while the meaning stays the nearest rotation is not a coherent state.

**1. What moved me, and whether my round-4 argument is answered**

My round-4 argument stands, now measured on the crate by one of the other reports. Its measurements also answer the claim that keeping a shared stored `w` costs nothing.
- **A shared stored `w` is not a shared axis, even before any move.** In 4,000 pairs with bit-identical `w`, the meant axes are a median 0.56u apart, worst 57u (u is one rounding unit of `f64`). The enclosure lane's two enclosures are disjoint in 37% of pairs. My model said the same (2,000 of 2,000 differ). (sure)
- **Squaring about `w` does cost something.**
- **Each frame's meaning moves.** Under the settled meaning it moves each frame's meant axis by a median 0.61u, worst 4.25u. The polar step moves it by a median 0.00u, worst 1.68u. The polar step leaves the meaning where it was; squaring about `w` moves the meaning to fit the stored bits.
- **An axis held outside the `w` slot is not protected.** A flat wall that holds its station's axis as its `v` keeps it in only 44 of 4,000 cases, against 871 under the polar step.
- **Frames made by `spun_onto` need an exemption.** `spun_onto` computes `u` and `v`, so under the agreed rule it re-squares. Keeping a cylinder's `w` equal to its cap's from birth would mean exempting the spin mints too. Under the polar step they share `w` in 652 of 4,000 from birth.
- **Origins drift more than axes, under either rule.** After 10,000 moves of a body 500 m out, a carrier's origin is 3.1e-12 m off the shared axis line under any rule. The polar step's axis drift over the same span is 4.9e-13 m. Keeping `w` removes the smaller of two drifts of one kind.
- **Does any reader at the least admitted ε decide differently?** These figures are derived from the measured sines; no pose reading was run. (likely)
- **The readers.** `geom_brep::directions_parallel` and `dihedral::normals_alignment` form the sine between two stored axes, lever it over the extent the answer is used over, and decide it at ε.
- **The thresholds.** At ε_min = 1.97e-13 m (K = 10), a sine is undecided once it exceeds about `1,800/L` u for an arm of `L` metres:

  | Arm | Sine at which it is undecided |
  |---|---|
  | 1 km box | 1.8u |
  | 100 m | 18u |
  | 1 m | 1,800u |

- **What crosses them.** After one move under the polar step the stored sine is a median 0.67u. So only parts of about 100 m or more, decided at about ε_min, with a pair built from a reference nearly along its axis, can turn exact-zero-coaxial into undecided.
- **Those pairs were already about 57u apart in meaning before the move,** and the `Interval` lane already reads them as apart. Squaring about `w` would have the `f64` lane read 0 there while the `Interval` lane reads them as apart: two lanes disagreeing about one fact.
- From ε ≈ 1e-12 m upward, with a 1 km arm, no pair at or below the median sine is affected (likely).

**2. My final state on the re-squaring rule**
- At a point scalar, `compose`, `carried_by`, `spun_about`, `spun_onto`, `turned_onto` and `reflected_by` take one polar step, except on the exact arm.
- `inverse`, `translated`, `with_origin`, `standing_at` and the signed permutations do no arithmetic that rounds, and never step.
- At an enclosure scalar the product is kept.
- Nothing is measured, charged or poisoned.
- The other four points are as agreed:
- three stored axes;
- no production door taking twelve numbers;
- STEP always built by `build_axes`, with no re-mint report;
- A6 reworded.
- **It is coupled to the meaning.**
- The polar step multiplies by a symmetric positive factor, so over the reals it leaves the rotation nearest the axes exactly where it was. It is therefore the re-squaring that keeps the settled meaning.
- Change the meaning to "`w` first" and the meaning-keeping rule becomes squaring about `w`. The enclosure lane's lift (`enclose_rotation`, the nearest rotation) would change with it.
- The rule, the meaning and the lift are one choice. (sure)

**3. The split, as a decision**

| | State P (recommended): nearest-rotation meaning, polar step | State W: `w`-first meaning, squaring about `w` |
|---|---|---|
| A frame means | the rotation nearest its three stored axes (settled this week) | the rotation whose `ẑ` is `w/|w|`, with `u` squared to it |
| Re-squaring | the polar step at every rounding product | squaring about `w` everywhere (products and spin mints) |
| `Interval` lift | encloses the nearest rotation (today's `enclose_rotation`) | encloses the `w`-first rotation; `enclose_rotation` changes |
| Makes true | re-squaring never moves a frame's meaning; the `f64` and `Interval` lanes read the same axis; no axis slot is special; one rule for every product | a shared stored `w` is a shared axis in meaning, and stays exactly shared under any number of common moves; the parallelism readings read an exact 0 for it at every ε |
| Costs | a shared `w` is not kept through a general move (about 10% of pairs keep it); at the least admitted ε, over arms of about 100 m or more, an ill-conditioned pair can read undecided where it read 0 | it reopens this week's settled meaning and changes the enclosure lift; it privileges `w` in products of two motions, which have no axis; an axis held in another slot (a flat wall's `v`) is still unprotected; origins still drift more |
| Reversible | yes | yes |

A third state, nearest-rotation meaning with squaring about `w`, keeps the bits but contradicts the meaning. I would not offer it.

**Better, later, under either state: hold a shared axis as data.** Several carriers that share an axis would read it off one held frame (a cylinder's seam as an angle on its station's frame), instead of storing coinciding columns. Every deterministic rule keeps that. This is a separate question, not part of this fork.

**Confidence:**
- One rule: sure.
- Polar step over squaring about `w`, given the settled meaning: likely.
- That the rule is coupled to the meaning: sure.
- The least-ε figures: likely (arithmetic on the measured sines; not run).

## For the orchestrator

- **What moved me.**
- The crate measurements in one of the other reports, all accepted as the numbers this report uses: meant axes apart before any move; each rule's movement of the meaning; the flat wall; `spun_onto` from birth; origin drift beside axis drift.
- That report withdrew the two-rule lean on the same evidence.
- **What did not move me: squaring about `w` "at no cost".**
- Its only gain is read where the `f64` lane would disagree with the `Interval` lane about the same pair.
- The same report's own "open edge" (the `w`-first meaning) is the condition under which it would be right. I have made that the explicit alternative, State W.
- **Measurement.** None new this round; I relied on the crate figures above. No worktree was made, and nothing of mine is in `/home/user/cad` or under `~/.local/share/cad-work/`.
- **Not checked.**
- No pose reading was run at ε_min. The undecided thresholds are `ε / (L·u)` arithmetic.
- Whether real sweep or boolean bodies contain pairs built from a reference nearly along the axis (the 57u tail).
- The provenance of the settled meaning. It was settled by designers this week and not put to Ev, so State W is a question Ev can still take up.
- **For the build lane, under State P.**
- Rows that assert a moved cylinder's cap normal equals its axis by bits flip. They become decisions at the band.
- `spun_onto`'s doc claims ("`w` kept", "`u` placed bit for bit") go.
- One function serves the exact arm and the polar step.
- `enclose_rotation` stays as it is.
