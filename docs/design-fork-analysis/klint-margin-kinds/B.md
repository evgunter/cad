**Decision: build no margin kind and no new column. ε belongs in the band a margin is held against, not in the margin. Move it there at the few sites that subtract it, and k-lint needs to know nothing about ε beyond the band columns it already reads.** Read only; nothing compiled or run.

## 1. Corrections

**The survey's ε-coupled list is mostly not a k-lint problem (sure).** Of its 12 decisions, seven are held against a band with no ε, which k-lint already exempts:
- `prove`/`proved` use `Band::least()` (`k_stats.rs:2816`, `proved` just below `prove_one_sided`). That covers:
  - `TouchZero` (`pose.rs:3036`)
  - `PairWindowRead::Width` (via `told`, `curve_pair.rs:2197`)
  - `Hull`'s ε reading (`spline_incidence.rs:637`)
  - `StretchInside` (`spline_known.rs:208`)
  - `ApartReach` (`ssi/pair.rs:764`, also a plain `f64`, which the probe does not record)
- The two `Clearance` reads use `Band::enclosure_sign()`.

`EdgePairPose::Clear` is not "once sign-only, once in metres": both calls are `proved` (`whole.rs:85,95`).

**Five remain:**
- `SeparatingRead::Gap` (`separating.rs:396`)
- `GateBoxSide` and `SideFaceReach` (`classify.rs:127,151`)
- `EdgePairPose::Parallel` (`pose.rs:2103,2453`)
- `PastEveryReach` (`solid_contain.rs:1398`)

**The survey missed at least two:**
- `DepthGapRead::Gap` (`depth_gap.rs:276,283`), padded in a helper
- `CarrierRead::PieceClearBy` (`on_carrier.rs:1917`), distance less a radius that can be a multiple of ε

**All seven have one shape.** They ask "is this distance more than the pad?" and act only on Positive. For `PieceClearBy` I read only this door, not its callers.

**The counts in the rows are stale.** The last nightly that linted (2026-12-19) flagged 344,319 / 417,072 / 526,508 samples at the three ε rows; the 2026-11-10 reading was 4,159 / 5,171 / 703. Rule 1 alone is 416,481. The sweep step failed in the 12-25 run, and the lint step has failed every night since 12-20. The print is capped at 200 flags per file, so I cannot say what share is ε-coupled.

**Ev has declined something close to a kind.** On PR 4567 designers proposed a kernel door that records a sample's kind. Ev: "i don't think i see the benefit to this / i'm not sure why it's semantically correct". Point 4 of PR 9460 was agent-written, and was approved with the whole K-stream section ("and the K-stream!").

## 2. Final state

**The rule:** a margin is a length of the model; the tolerance it is held against is the band's.

**What a person writes:**
- Today: `Margin::of(gap − pad)` against `band`.
- Then: `Margin::of(gap)` against `band.padded(pad)` (`predicate.rs:973`). Positive still means `gap ≥ Kε + pad`, up to rounding.
- Where a computed rate scales the pad (`Parallel`) or the radius is computed (`PieceClearBy`), a `Band` cannot hold it. There the margin is floored at zero: a lower bound on a distance that falls below zero says nothing. `Margin::less_reach_floored` already states this.

**The sample:** unchanged. `band_zero` and `band_escalate` carry the pad.

**What k-lint says:**

| case | today | then |
|---|---|---|
| contact | margin −24ε, flagged by rules 2 and 3 | margin 0, outcome zero, no flag |
| near miss, 1e-5 m at ε = 1e-9 | flagged | flagged |
| ordinary | judged in metres | same |

Rule (4) leaves the live lint. Its name and floor stay only in the test that re-derives the M7 thresholds.

**Optional:** when a flagged margin is the same multiple of ε at two ε rows, print "this margin is a multiple of ε; the pad belongs in the band". This diagnoses; it exempts nothing.

## 3. Argument

**For:**
- The kind would describe a defect in how the margin is written. The survey shows why it cannot fit: one decision is metre-sized when apart and pure pad at contact.
- The tree already does this. `Round::clear_of` moved ε into `Band::padded` on 2026-12-24 "so the margin is a length of the model" (`work/embed/main-red-the-ray-wall-twins-…`). `FitAllowance::clearance_band` and `past_twice_the_band` use it too. The pose's clear screen was floored on 2026-12-15 for this symptom.
- It also removes in-band readings on the negative side, which rule 1 counts and no k-lint rule can excuse.

**Strongest alternative: the sample carries how much of the margin is ε**, derived by the probe as it computes. It is per sample and true by construction, so it beats a declared kind. It loses because it adds arithmetic to the probe, misses pads that enter as `f64` (`separating.rs`'s does), and preserves a mixture nobody needs.

**Others:**
- **Kind per decision:** false for mixed decisions, nothing checks it, and under rule (4) it silences the 1e-5 near miss while contacts still flag.
- **Kind per call:** fixes the mixing, but is still unchecked.
- **k-lint infers it across ε rows:** good as a diagnosis; as an exemption it is a guess.
- **Do nothing:** coherent, but contacts stay flagged as near misses.

**What this does not catch:**
- Nothing stops a new site subtracting ε. It flags at contact, which is loud, but only once the gate is readable.
- Refinement walks, the stale 4e-5 floor and rule 1 are untouched, so **this does not turn the gate green**.
- A gap smaller than the pad reads as zero, like a contact.

**Prerequisite (sure of the arithmetic):** a refusal offers "tighten below |m|/K", with K = escalate/zero (`predicate.rs:743`). A padded band's ratio is wrong for that: a 30ε gap under a 24ε pad would be offered about 22ε, where the true figure is about 0.88ε. The band must keep the run's ε for the offer. I did not check whether these screens' refusals reach a user.

## 4. Ratified text

- **PR 9460, point 4:** replaced. Agent-written, approved by Ev; I found no copy in geom-core's README.
- **K-REPORT "Ruling: the ε-coupled family (rule 4)":** retired for live rows. Added in `e63ab06e821` (PR 239, no comments); I found no Ev ruling on rule (4) itself. Ev's ruling on PR 243 (gate, and never change geometry to silence it) stands.
- **DESIGN `[tolerance.margins]`:** add one sentence stating the rule. This needs Ev.

## 5. Size and order

Small to medium: about seven sites, the offer fix, and a k-lint deletion.
1. First, alone: `GateBoxSide` and `reach_clears_on`, floored at zero. This needs no offer fix and no ruling.
2. The offer fix, then the padded sites.
3. Remove rule (4) from the live lint.

Each site needs an old-equals-new check on Positive, as `Round::clear_of` had. Records will change: some Negatives and escalations become Zero.

## 6. Confidence

- **Framing rejected:** the question assumes k-lint should learn about ε.
- Sure: no declared kind; the seven exemptions.
- Likely: the band as the home; the site list is complete enough to start, not exhaustive.
- Unsure: whether the optional diagnosis earns its place.

## Defects off the question

- `Band::tolerance_deciding` is already wrong for today's padded bands (above).
- `docs/predicate-dimension-audit.md:481` cites k-lint's `CONSTRUCTION_COUPLED`, which no longer exists.
- The nightly pin accepts any exit 2, so growth from about 10,000 to 1.29 million flags showed only as a warning. `the-large-k-pin-cannot-see-a-new-rule-1-family-inside-its-count` covers part of this; the growth needs its own reading.
- `bool-pair-gap-…` cites `boolean/separating.rs`; the file is now `crates/topo/src/separating.rs`.