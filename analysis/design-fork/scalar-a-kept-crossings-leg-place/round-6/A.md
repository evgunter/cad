**What moved me: nothing on the lean.** C's reason is the one I gave for the cap in round 3: under the cap every straddle's reach shrinks with ε, so in band's "a tighter tolerance may decide it" holds everywhere. I weighed it in round 4 and weigh it the same now, for three reasons from the tree.

- **What the user reads is already true without the cap.** A coarse-edge straddle ends on `PointInSolidError::Escalated`. Its summary says "undecided at this ε" (`solid_contain.rs:597`), and its ending says "move the point clearly inside or outside the face". Both statements are true. No tolerance is offered (`Shows::Unresolved`). What becomes false is one code doc's description of the class, on a rare case.
- **That doc can be fixed without Ev.** `RayFault::InBand`'s doc lists the kinds an in-band reading can be: "a margin in the band, which a tighter tolerance could decide, or an enclosure reaching past the band's edge, which only a narrower box could". The tree's actual rule comes first: `Kept::of` keeps every readable margin in band, and `Refusal`'s doc ranks by margin before it speaks of a tighter tolerance.
  - The remedy is a third kind in that doc (and in `Rung::InBand` / `Kept::InBand`): "or a reach longer than the band, which only a looser band or a finer parametrization moves".
  - These are code docs, not ratified text, so this is the agents' call and needs no ruling.
- **The cap's effect is as small as both numbers show.**
  - Where the cap shortens the reach a lot (an edge coarse at a loose ε), the walk proposes only about zero ÷ (sine × step) of the edge's crossings and blocks the rest.
  - Where the walk proposes most crossings (B's edge with parameters near 10⁴, at ε 1e-12), the cap shortens the reach by a factor of only 1 to 2.
  - Against that, it changes DL5.2 text Ev ratified eleven days ago (`3606d1cebb7`, PR 8145) and brings back the sine term that PR removed.

**Is my argument answered?** No. C's point is the benefit I already counted. It changes neither the cost nor the size of the gain. B's round-4 numbers agree with mine and add the tight-ε factor above.

**Lean: no, likely.** If Ev says yes, all three of us agree on the form: factor two, worded "where the crossing is posed", landing after PR 9181's sentence 1 and as its own unit after the leg unit.

**For Ev: unchanged from round 4.** If the orchestrator merges the three reports into one For Ev, the case for yes should appear as C states it (it makes "a tighter tolerance may decide it" true of every straddle). Beside it, my answer in one line: "That claim is false only in a code doc, on edges whose parameter steps coarser than the band; the doc can say so without a ruling, and nothing you read in the refusal is false either way."

**For the orchestrator (one addition).** If Ev declines the cap, or before Ev answers, add the third in-band kind to `RayFault::InBand`'s doc, `Rung::InBand` and `Kept::InBand`. It belongs with the leg unit, because that unit is what first files a reach longer than the band in band.