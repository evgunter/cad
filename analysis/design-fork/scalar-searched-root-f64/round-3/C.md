## For Ev

**Where a searched crossing's root stands at `f64`** (PR 9147; PR 9001 and the admission-floor question sit beside it).

Agreed:
- Each crossing is posed first, at the rounding reach R, on its lever L/s. L is the magnitudes its residual is formed from, read from above; s is a lower bound on its sine.
- Steep (L/s within R): the bracket PR 9147 proves.
- Shallow: the root is placed, not refused.
- Until R is threaded through `Tol` (its own unit), the session box stands in for R. The box is R's lower bound wherever a run is admitted.

A shallow root's place is ill-posed at `f64`, because it is read on L/s. The two ends of a bracket around it are not: each is the residual's sign, read on the residual's own lever L. Deciding the ends instead of the place is a re-posing, as "Re-posing, never charging" asks. It stands on the one premise every reading of that residual already stands on: the admission rule covers the residual's chain. The steep bracket depends on it more tightly, and the door's ON check equally. Whether the chain is short enough is the admission-floor question, settled once for every reader. No site counts its own chain.

Sentence for "Float rounding", after "never a site's own constant":
> A searched root's place along its curve is a quotient, its residual over its crossing's sine, posed on the lever of the numbers the residual is formed from over a lower bound on that sine. Past the rounding reach the place is re-posed, not refused: the root is held in a bracket whose ends are the residual's signs decided past the band, with the residual's slope decided of one sign across it, and readers read through the bracket.

DL5.2 clause, after "the enclosure of the model's root its search proved":
> At `f64` that enclosure is a sign change read as real numbers, each sign posed within the rounding reach: a steep crossing's on its lever over its sine, a shallow crossing's bracket ends on the residual's own lever.

One ruling is left, and it belongs with PR 9001: **may an `f64` door read `Interval`?**
- **No.** The band-decided bracket is final. It is at least 2Kε/s of arc wide, and a trim edge inside it refuses.
- **Yes.** The shallow bracket's ends and slope are proved at `Interval` from the stored numbers, and the door re-reads them there. The bracket is narrower: an estimated 1e-9 m against 2e-8 m at ε 1e-12, a 1 km part and sine 1e-3. The steep side and the ON check still read `f64`. In the sentence, "decided past the band" becomes "proved at `Interval` from the stored numbers".

Either way, PR 9147 lands now with the band-decided bracket. Under "yes", nothing stored and no reader changes.

## For the orchestrator

**Q1: C's position holds, and README "Float rounding" settles it.** That section defines R as "the longest lever over which a short chain's rounding still fits the headroom", says "no site charges it", and says R is "never a site's own constant".
- A's (units ÷ 16) × L is a site's own constant charged against R. Ratified text already excludes it, so PR 8299 (open) is not needed. PR 9160's `2·(POINT_CHAIN_ULPS+2)·L < SHORT_CHAIN_ULPS·R` has the same shape: flag it to CONIC.
- B's objection lands harder on the steep side. The band ends need δ < Kε at L. PR 9147's adjacent-float signs are rounding read as reals, sound only while δ/s fits the headroom: the same premise, multiplied by 1/s. The ON check reads at L. So `Interval` on the shallow ends frees nothing in the composite from the premise.
- Where the chain is long there are two remedies, both ratified or already filed:
  - The squared residual is README's own example ("a squared residual over a small 2r … re-posed (as a distance)"). B's chart-frame re-pose is that, as its own unit, with `a-conics-walk-…-reads-its-distance-from-the-surface`.
  - Rational de Boor is a sample owed to `world-difference-chains-exceed-the-admission-floor-at-the-diagonal`.

**Q2: this is sequencing plus one final-state question, and that question is PR 9001's.**
- Ev's "just use interval" (PR 6329) means the lane: `[simple.conditioned]` says "the `Interval` lane exists for what must account for it".
- `[scalars]`' "enclosure of one real at a point" names a role. It does not let an `f64` run read `Interval`; 9001 asks exactly that and is unanswered.
- The band bracket goes first. `Interval` can later replace it behind the `Encloses` seam (`scalar/the-door-takes-the-enclosure`), with `Along { arc, over }` and readers unchanged.
- The door must then re-read at `Interval`, because a proved sign below the band can read otherwise at `f64`.

**Q3: the interim is the band bracket, and it is ratified text applied.**
- `[simple.conditioned]`'s two steps plus "Re-posing, never charging": the place at L/s becomes two signs at L. The least-turn clause covers only cases where no re-posing removes the pole.
- DL5.2: a sign change is the enclosure the search proved, and readers decide or refuse.
- C5: a slope of one sign gives one meeting.
- Main's reach on the box-shallow side, by contrast, decides the place at L/s with no proof that L/s is within R. That keeps a filed gap: PR 6380's practice allows it, but it is not ratified text applied.

Tiers until R is threaded: L/s ≤ box takes 9147's bracket; L ≤ box < L/s takes the band bracket; L > box (always box-shallow) keeps main's reach unchanged. That last tier is the floor fork's door, and A's refusal there is that door arriving early.

Trims on the box-shallow side that fall between main's ε/s and the bracket newly refuse. The 9147 lane lists them in the PR body at three ε plus the tour (owed back under PR 7140). **If any existing row moves, take B's fallback** (main's reach on the box-shallow side) and land the bracket with the threading. Either way 9147 does not wait on Ev.

**Agreement.**
- A agrees, except keep versus refuse at L > box, which is sequencing on the floor fork. B's remaining split is PR 9001's question: fold it into 9001 rather than opening a new `[ev]`.
- Taken from B: the slope is decided (proved under "yes"), plus the chart-frame re-pose.
- Taken from A: one L helper shared with PR 9160's `span_reach`. Share L, not 9160's R computed off a band.
- The sentence goes to Ev in its own `[ev]` PR or on 9001. PR 9147 does not wait for it.
