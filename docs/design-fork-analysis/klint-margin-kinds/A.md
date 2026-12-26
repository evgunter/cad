**Recommendation:** the recorder should measure how much of each margin is ε. Nobody declares it. k-lint then judges what is left. No per-decision kind.

## 1. Corrections first

**Seven of the twelve "ε-coupled" decisions are already exempt from rules 2 and 3.** Where they subtract ε, they are decided on a sign-only band (`Band::least()` or `enclosure_sign()`), which is under `AMBIENT_BAND_MIN`:
- `TouchZero`: `prove`, `pose.rs:3036`
- `PairWindowRead::Width`: via `told`, `curve_pair.rs:2201`
- `SplineChartRead::Hull`: only `past_zero` subtracts ε. The banded read (`spline_incidence.rs:486`) is a plain gap.
- `StretchInside`: `k_stats::proved`, `spline_known.rs:208`
- `ApartReach`: also `proved`, and at `f64` (`ssi/pair.rs:764`), so `Probe` never records it
- both `Clearance`s: `turn.rs:849`, `side.rs:970`

The survey says "also read for sign only" of the last two alone.

**That leaves five judged against ε:** `SeparatingRead::Gap`, `GateBoxSide`, `SideFaceReach`, `EdgePairPose::Parallel` and `PastEveryReach`. The survey omits a sixth, `EdgePairPose::Tilt`, measured at exactly 2Kε.

**`Gap` has no one kind either.** `apart_along` subtracts the pad (`separating.rs:388`) and `part_no_deeper` does not (`:407-422`). `past_less` likewise reads `Parallel` with its pad, then without (`pose.rs:2176`).

**The gate is already red.** The nightly pins the large-K lint at exit 2 (`nightly.yml`), so nobody acts on one of these flags today. In the 2026-11-10 sweep this class gave 1164, 1125 and 703 rule-2/3 rows at the three ε. That predates two pose changes (`Clear` now reads 0 at contact, `Parallel`'s pad doubled). Restoring the gate requires ruling on it.

## 2. Final state

**A person adding a decision writes nothing about kind.** They bring ε into a margin through `BandWidth::at` (`predicate.rs:640`), which geom-core's README (DL5.2) already requires.

**The recorder.** `Probe` carries a second number beside its value: the value's rate of change with the run's band widths.
- `BandWidth::at` seeds it, through a `Real` method that defaults to `from_f64`, as `lit` does. `Sym` forwards it.
- Arithmetic propagates it by the ordinary derivative rules. The value channel, and so every decision, is unchanged.

**The sample** gains one column, `eps_part`: the metres of the margin that come from ε. For `Gap` at contact, margin = −24ε and `eps_part` = −24ε. Let `rest` = margin − `eps_part`.

**k-lint**, for definite outcomes on an ε band:

| case | says |
|---|---|
| ordinary (`eps_part` = 0) | rules 2 and 3 as today |
| near miss (ε < \|rest\| < floor) | flagged: rule 3 reads `rest`, rule 2 reads the margin |
| contact (\|rest\| ≤ ε), \|eps_part\| ≥ Kε + ε | tallied per decision and printed, not flagged |
| contact, \|eps_part\| nearer than that | flagged: "the pad sits on the band's edge" |

The contact test needs no new constant. It asks whether everything within ε of touching gets the same answer. 24ε and 2Kε pass; the old pose pad of exactly Kε, where rounding chose the outcome, fails. Rule 1 is unchanged.

Rule 4, its 150·ε floor and `lint_sample_under` are deleted, since they judge no live row. The provenance test keeps the one old name, to exclude it from the floor's population.

## 3. Argument

- **The kind belongs to the sample, not the decision.** One `Gap` decision is 24ε at contact and 1.9e-4 m at the next pair up.
- **The fact is already in the arithmetic.** A declared word is a second copy that nothing checks. This follows the principle in `scripts/gates/README.md`, though its rule is written for censuses.
- **It reaches pads subtracted in helpers and pads scaled by a rate**, which the survey says it cannot see.

**Strongest alternative: a typed door, `Margin::less_width(BandWidth)`,** which records the pad. It is explicit and smaller, but `gap - pad.at()` still compiles, so a forgotten door is silent in the record. It also cannot express `rate·(L/2 + ρ + 2e)` or a lever of `L + 2e`.

**Others:**
- *Kind on the enum (PR 9460 point 4).* It cannot be true of `Gap`, `Parallel` or `SideFaceReach`. Under rule 4 as it stands, contacts still flag and near misses at tight ε go quiet.
- *Per-family floors.* They keep the name list and need a measured era per family.
- *Compare the three ε files.* No kernel change, but rows do not align: sample counts differ by ε.
- *Build nothing, or make rules 2 and 3 advisory.* Coherent, and cheapest. It gives up the #99 class at 1e-9 and 1e-12, where only rules 2 and 3 see it. This is the fallback if Ev thinks those rules have not earned their upkeep.

**Not caught:**
- A margin that is wrongly all ε reads as a contact. The printed tally is the only sign.
- ε that arrives as a bare `f64` is invisible, so the row is judged as ordinary and usually flags. Known cases: `separating.rs:388`, `region.rs:852`, `Margin::less(band.…)` at `pair_section.rs:235` and `on_carrier.rs:447`.
- The rate is first order. A non-finite rate must be treated as "no ε part".
- Refinement walks still flag. That is their own row.
- Angles are still judged as metres. I found no evidence that this misjudges anything, so I would not build it.

## 4. Ratified text

- **PR 9460, K stream point 4** (a declared kind column). Agent-written; Ev approved the section as a whole ("and the K-stream!"). This keeps "k-lint reads a property, not names" and replaces "declared with the decision". I found no copy in geom-core's README. **Ev should confirm the change.**
- **`docs/K-REPORT.md`, "Ruling: the ε-coupled family (rule 4)"**, including "explicit allow-list, never inferred". It came with the M7 floor refresh (`e63ab06e821`, 2026-08-07). I did not find Ev asking for it.
- Ev's gate ruling (PR 243) stands.

## 5. Size

M overall. `Probe`'s operations are the bulk. About 30 files construct `Probe(x)`, so it needs a constructor.

**Can land first, alone:**
1. The four bare-`f64` sites take a `BandWidth`. `separating.rs:388` is already owed on `from-f64-sites-the-split-left-on-the-bare-door`; its test knob must become one too.
2. One CSV row writer beside `MarginSample`, replacing the hand-copied headers (`k-lint-csv-header-unpinned-against-five-producers`).

Then the rate and column, then k-lint's rules.

## 6. Confidence

- Kind is per sample, not per decision: **sure**.
- The seven exemptions: **sure**, from reading; nothing was run.
- Deriving beats declaring: **likely**.
- The contact rule clears the measured rows: **likely**; it needs one fresh sweep.
- Worth building rather than going advisory: **likely**, and Ev's call.

I rejected the framing in part: "what kind is this decision" is the wrong question.

## Defects off the question

- `bool-pair-gap-…` cites `crates/topo/src/boolean/separating.rs`; the file is now `crates/topo/src/separating.rs`.
- `K-REPORT.md`'s "this roster is a RECORD" passage still describes `EPS_COUPLED_PREDICATES` as live and cites old `lib.rs` lines. The 2026-12-26 note retires it further down.
- `k-lint/src/main.rs`'s header mentions rules "2, 3 and 5"; there is no rule 5.
- `EdgePairPose::Clear` is used for "short of half a turn" (`whole.rs:86`) and "clear by a distance" (`:96`): one name, two questions.