## For Ev

**Recommendation (likely): one rule.** A carrier's frame moved by a motion (`carried_by`) is the same product as two motions composed (`compose`). It takes the same polar step, `M − ½·M·(MᵀM − I)`, with the same exact arm. A *written turn* is a turn whose nine entries are each exactly 0 or ±1, and the exact arm stores any product with a written-turn factor as computed. Two carriers stop sharing their stored `w` bit for bit after a general move, and nothing the kernel holds is lost by that.

**1. One rule or two, and what "two carriers share an axis" means**
- **One rule.**
- `frame.carried_by(m)` and `m.compose(frame)` are one motion with one arithmetic: the same linear product of the columns, and the same image of the origin.
- Under two rules (squaring about `w` for `carried_by`, the polar step for `compose`), one motion would store two different frames depending on how the caller spelled it. That is the same disagreement the exact arm was kept to prevent between `compose(translation, f)` and `f.translated(t)`. The two-rule state is not coherent by the argument we all used in round 3. (likely)
- **What "share an axis" means.** A stored `f64` frame means the rotation nearest its three axes (its polar factor), which the neighbouring question settled. So two carriers share an axis when their two rotations carry `ẑ` to the same direction.
- **A shared stored `w` is not a fact of the meaning. It is an accident of bits, even at construction.**
- The polar factor's third column depends on all three stored axes, not on `w` alone.
- I modelled 2,000 pairs of frames built from one `w` bit for bit and two different references. The two rotations' axes differ in **2,000 of 2,000** pairs, by up to about 25u, where u is one rounding unit of `f64`.
- The `Interval` lane, which encloses a frame's polar factor, therefore already does not hold a cylinder and its cap as coaxial bit for bit, before any move.
- Only the `f64` lane, reading the axes one at a time, sees a shared `w`. Keeping that bit-sharing through a move (as the bare product and squaring about `w` do) preserves an agreement that the meaning never had.
- **The relationship is held elsewhere.** The kernel holds "the cap closes the cylinder" by construction and by topology:
- the circle edge the two faces share;
- the coincidence records (DESIGN's canonical places: "whether faces lie on one surface" is the act that decided it).

It is decided at the band, never by equal bits.
- **Squaring about `w` is the coherent alternative only with a different meaning.** If you want a shared stored axis to be a fact the kernel holds, change what a frame means: "the rotation whose `ẑ` is the stored `w` exactly, with `u` squared to it", not the polar factor. Then square about `w` everywhere, `compose` included, and still under one rule.
- That reverses this week's neighbouring answer and the `Interval` lane's polar lift (`enclose_rotation`).
- It privileges `w`, which a product of two general motions has no reason to do.
- I do not recommend it. It is the only state in which the measured 4,000-of-4,000 counts as a gain.

**2. What reads a shared axis today, and after a general move under this state**
- **Decisions about axes** (coaxial, parallel, perpendicular, a cap square to its axis) read the band: ε, or a band levered by the extent they act over. A few u over the part's extent is far inside it. This is the same before and after.
- **No production reader compares two frames' stored axes by their bits.** That holds by the other reports' searches and by mine (likely).
- The bit-exact readers that exist (`topo::injective`'s `stated_parallel`, `sweep::skin`'s still-step test) read *line directions*.
- A line's direction moved by a motion is normalised as a function of its own image alone, so two equal directions moved by the same motion stay equal under this state.
- Not checked: whether any reader compares a line's direction with a frame's `w` by bits after a move. If one does, it is reading the accident above.
- **At the least admitted ε**, a zero read off a shared `w` becomes a few u over the part's extent. That is the rounding of a short chain, which the admission rule places in the `(K−1)·ε` headroom for every computation, not only for this one.
- The polar meaning never had that zero, so a reader that would decide on it was reading the `f64` lane against the meaning.
- **After a general move**, a reader at the band reads what it read before. `stated_parallel`, on lines, is unchanged.

**3. What else changes in the round-3 state**
- **Nothing changes in the state itself.** Columns are stored; no production door takes twelve numbers; STEP builds by `build_axes`, with no re-mint report; a product at a point scalar takes one polar step with the exact arm, and at an enclosure scalar is kept; ASSEMBLY A6 is reworded.
- **One rule is added, so that this does not come up again:** no reader treats equal stored bits of frame axes as a geometric fact.
- DESIGN `[one-way.readings]` already exempts "identity of stored bits on which no topology decision depends". That covers fast paths, and it rules out exactly this use.
- The README needs no new text. The build lane should add a test that moves a cylinder and its cap by a general turn and still decides their circle edge at the band, at the least admitted ε.

**Confidence**
- One rule: likely.
- That a shared stored `w` means no shared axis under the polar meaning: sure as mathematics, measured in a model.
- That no production reader compares frame axes by bits: likely, by search.

## For the orchestrator

- **What moved me.** The measurement in one of the other reports: under the polar step, 370 of 4,000 pairs still share `w`. It is real, and I accept it as measured.
- **What did not move me.** That report's conclusion, to square `carried_by` about `w` and keep the polar step for `compose`.
- The two are one product, so two rules break the agreement between spellings that the exact arm was kept to protect.
- The bit-sharing the measurement protects is not shared in the settled meaning, even before the move.
- That report itself marked what to do with the result "unsure".
- **Is my earlier argument answered?** My round-2 line that a product "has no reason to favour `w`" is challenged only for carriers. Under the polar meaning a carrier's frame has no reason either: its `w` is a stored column, and its axis is what the meaning says.
- **Measurement.** A Python model run with `-I`:
- frames built from one `w` by projecting and normalising two random references;
- polar factors computed at 200-bit precision by Newton iteration;
- the third columns compared.

Result: 2,000 of 2,000 differ, worst about 25u. The 25u is larger than I expected from the frames' few-u stretch. My construction may be looser than the crate's mints; the sign of the result does not depend on the size.

The crate was not built. The scratch directory under `~/.local/share/cad-work/` is removed, and `/home/user/cad` is untouched.
- **For the build lane**
- Rows that assert a moved cylinder's cap normal equals its axis by bits will flip. Rewrite them as decisions at the band, not by keeping bits.
- One function serves the exact arm and the polar step for `compose`, `carried_by`, `spun_onto` and `reflected_by`.
- Trace any reader that compares a line's direction with a frame's `w` by bits (unchecked here).
- **If Ev chooses the alternative meaning** (the rotation squared about `w`), it reopens the neighbouring question's answer and `enclose_rotation`. It is a decision for Ev, not something the build lane applies.
