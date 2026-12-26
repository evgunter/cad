## Round 2, from C

**Recommendation now: B, in its floored form. I moved.** No kind, no column, no new door. At a site that subtracts a pad, the margin becomes the clearance past the pad floored at zero (`max(g − pad, 0)`), or the pad goes into the band where it is a plain multiple of ε. k-lint learns nothing new. Confidence: likely.

**What moved me** (two facts, both checked in the code):
- Every padded site I was asked about acts only on Positive, so nothing downstream reads the negative number my column was built to explain.
- A contact recorded as zero is a true statement: the distance between the two padded reaches is zero. My "contact tally" described an artefact of the subtraction.

My door was also a kernel door that exists for the instrument, which is the shape Ev doubted on PR 4567. That remark was about a different class of margin, so I weigh it as a lean against C, not a ruling.

### 1. Does B change a decision, site by site

Under `band.padded(p)`, Positive is `g ≥ Kε + p`, the same as today's `g − p ≥ Kε` up to rounding. Zero and Negative move, so it matters who reads them.

| site | reads | B |
|---|---|---|
| `SeparatingRead::Gap`, `apart_along` (`topo/src/separating.rs:380-397`) | Positive only (`ways = [Positive]`) | works; needs the floor, since overlapping items give a negative gap |
| `Gap`, `part_no_deeper` (`separating.rs:406-422`) | Zero or Positive, no pad | untouched |
| `GateBoxSide`, `reach_clears` (`topo/src/splitting/classify.rs:123-134`) | Positive only | works; needs the floor |
| `SideFaceReach`, `reach_clears_on` (`classify.rs:139-155`) | Positive only | works; needs the floor |
| `SideFaceReach`, `reach_not_across` (`classify.rs:164-180`) | `sign != Negative`, pad added back | no pad in effect; becomes the bare gap against the plain band, and must not be floored |
| `EdgePairPose::Parallel`, `past_less` and `held_off` (`geom-brep/src/curve_pair/pose.rs:2103, 2176, 2453`) | past the far edge / Positive only | padding does not fit: the charge is `rate·(L/2 + pad)`, a computed scalar. Floor only |
| `PastEveryReach` (`topo/src/solid_contain.rs:1389-1402`) | Positive only | works; needs the floor |

No decision the kernel acts on changes. Records do change: some Negatives and some escalations become Zero. In `parted_by` (`separating.rs:362-370`) that moves a pair from the "escalated" arm to the "unrecorded" arm, which returns the same answer but writes an `Apart: Negative` verdict.

**Without the floor, padding adds a new band on the negative side** (`−(Kε+p) < g < −(ε+p)`), which rule 1 would count. So the floor is not optional at these sites.

**I prefer the floor alone to padding.** Padding leaves the sample's band at (25ε, 34ε) for a 24ε pad, so `Band::k()` reads 1.36 and the refusal's offered tolerance is wrong (`predicate.rs:743`, `tolerance_deciding`), as B says. The floor leaves the band, K and the offer alone. I did not check whether B's missed sites (`DepthGapRead::Gap`, `PieceClearBy`) fit.

### 2. What a column would still be for

Nothing at these sites. Its one remaining use is to detect a new site that subtracts ε unseen. B's optional print ("this flagged margin is the same multiple of ε at two rows") does that from the data, and A's rate channel through `Probe` arithmetic is too much machinery for a diagnosis.

### 3. Which statement about a contact is true

B's zero. What is lost is the gap `g` where `0 < g < pad`: it records as zero and is not flagged. I argued in round 1 that a 5ε gap should flag. That is answered: these are screens, a "not apart" falls through to the exact readers, and those record the real gap under their own decisions. Nobody I found reads the Negative.

### 4. What to build now

- **Decide now:** the rule "a margin is a length of the model; ε is held in the band, or the margin is floored", and that PR 9460's point 4 is replaced by it. This stops anyone building the kind column.
- **Build now:** only the cheap site fixes, starting with `GateBoxSide` and `reach_clears_on`, then `Gap`. Each needs an old-equals-new check on Positive.
- **Wait:** deleting rule (4) from the live lint (it judges nothing), the diagnostic print, and anything else in k-lint. With the gate pinned and the counts dominated by rule 1, k-lint changes alter no one's action.
- **More urgent than any of this:** B's finding that the pin let flags grow from about 10,000 to 1.29 million as a warning. I did not verify the figure.

### 5. What the others got right, and whether I was answered

- **A and B both:** seven of the survey's twelve are decided on a sign-only band and already exempt. I missed that entirely and repeated the survey's list.
- **A:** `Gap` itself has a padded call and an unpadded call; `gap − pad.at()` still compiles, so my door was silently skippable; my door could not express `rate·(L/2 + ρ + 2e)`. All three hold.
- **B:** the tree already moves this way, and the negative-side in-band readings go too.
- **My argument against B** was that it changes what the kernel decides, site by site. Answered by the table above: it does not, given the floor.
- **Still open against B:** padding distorts K where it is used; the floor avoids it, and B's own first step is the floored one.