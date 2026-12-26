## Recommendation, in one line

Do not build the per-decision "kind" column. Have each sample carry the ε-term that is inside its margin (a signed number of metres, 0 for most), supplied by the door the margin is built through, and have k-lint recognise a contact from that number. Everything else is judged exactly as today. Confidence: likely.

## 1. Corrections to the premise and the survey

- **"ε-coupled" names two different things.** The brief's definition ("with the parts exactly touching, what is left is a multiple of ε") fits a *clearance less a pad*: `SeparatingRead::Gap` is `gap − 2·pad` (`crates/topo/src/separating.rs:380-397`, pad from `crates/topo/src/boxes.rs:306-313`). It does not fit a *refinement stop test*, whose geometric term is never zero and is driven down to ε by the loop: `PairWindowRead::Width` is `speed·(pr−pl) − ε` (`crates/geom-brep/src/curve_pair/pose/window.rs:523, 552`), and the retired `props_quad_converged` was `1024·ε − width`. Rule (4) was cut for the second and the survey's list mixes both.
- **`SplitClassifyRead::SideFaceReach` checks out, and is stronger than the survey says.** `reach_not_across` adds back the pad that `reach_gaps` subtracted (`crates/topo/src/splitting/classify.rs:164-188`), so that call's margin is the bare gap: one variant, one ε-coupled call and one ordinary call. A word per decision is false there.
- **"Every live margin is judged as an ordinary one"** holds for definite rows against an ε band. Sign-only rows are still exempt, by the `AMBIENT_BAND_MIN` threshold (`tools/k-lint/src/lib.rs`, `lint_sample_under`, ~690-712).
- **Nobody acts on a red today.** The nightly's large-K step is pinned red: exit 2 is expected and a pass is the error (`.github/workflows/nightly.yml:562-594`). Ruling the pads is condition 3 of six for restoring the gate (`work/instr/k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs.md`, "Routed"). So this decides what the restored gate says, not tonight's result.
- **Two of the four approved kinds need nothing.** A lever-arm margin is a length by signature (DESIGN `[tolerance.margins]`; `Margin::levered`, `crates/geom-core/src/predicate.rs:1961`), so "judged as metres" is correct. Sign-only is already a fact of the sample's band (`MarginSample::reads_sign_only`, `crates/geom-core/src/k_stats.rs:4910-4926`).

## 2. The final state

**What the issue is evidence of:** a margin that holds ε was decided at an offset the sample does not record. The sample carries the band but not the multiple of ε folded into the margin, so k-lint is asked to guess it from a name.

- **A person adding a decision** writes no kind. Where a margin subtracts a pad, they write `Margin::of(gap).less_width(pad)` with `pad: BandWidth`, instead of `Margin::of(gap − pad.at())`. `BandWidth` is already the type for "a multiple of ε, built only from a Band or the Tol" (`predicate.rs:616-645`), and `Margin` already carries typed terms (`Margin::less`, `predicate.rs:2126`).
- **The sample** gains one field and CSV column, `eps_term`: the band-width term inside the margin, in metres, signed, 0 where there is none. For the Boolean pair gap it is −24·ε.
- **k-lint** computes the geometric term `g = margin − eps_term`.
  - **Contact** (`|g| ≤ band_zero`): the geometric term is a zero as the kernel itself classifies zeros. Not a finding; read as a zero is (counted, tallied by the zero arm if it uses more than 1% of ε). All 541 `bool_pair_gap` rows per ε row are this, including the ones at 24.003·ε (g ≈ 3e-15 m).
  - **Near miss** (g = 1e-5 m at ε = 1e-9): judged by rules 1 to 3 on the margin, as today, and flags.
  - **Ordinary margin** (`eps_term = 0`): unchanged.
  - Rule (4) and `ERA_EPS_COUPLED_PREDICATES` stay for the committed eras only. No live name list, no per-family floor, no new threshold.

## 3. Argument, alternative, what it misses

**Why.** A contact is a coincidence. k-lint already accepts a zero-classified margin that sits ε from flipping; a contact sits a pad from flipping and is the same fact written through a subtraction. The knowledge is per sample because the truth is: the same decision is metre-sized far apart and exactly the pad at contact, and one variant is asked with and without the pad. It is derived from what the site computes, so nothing is declared twice and nothing unverifiable is written.

**Strongest alternative: the approved state** (a kind declared per decision, k-lint gating on it with a rule (4) floor). It loses on four counts:
- the kind is not a property of a decision (SideFaceReach, `EdgePairPose::Clear`, the five length-and-lever variants);
- nothing checks the word, across 255 enums;
- rule (4) as it stands still flags every contact (24·ε < 150·ε), so it needs a floor per family, which is k-lint holding a copy of the kernel's pad (`scripts/gates/README.md`, "never ... a checked-in copy of what the tree already says");
- it silences near misses at tight ε (a 10 µm gap at ε = 1e-9 stops flagging).

**Other states considered.**
- *Build nothing*: coherent only if the gate is never restored; contacts flag forever.
- *k-lint infers contacts from "same |m|/ε on all three rows"*: no kernel change, but it is a heuristic across files whose row counts differ, and rounding (24.003·ε, Kε − δ) breaks it.
- *Put the pad in the band* (`Band::padded`, `decide_past`): right where a site really asks "is this length past a widened band", but that changes what the kernel decides, site by site; not something the instrument should force.

**What it does not catch.**
- A pad subtracted by hand before `Margin::of` records `eps_term = 0` and flags as today. That is the loud direction, but misdirected. `.at::<T>()` has about 105 call sites in production `src`, many not margins; a site-marker census on `BandWidth::at` could narrow this and I have not sized it.
- Refinement stop tests still flag by construction. They belong to `refinement-walks-flag-rules-2-and-3-by-construction-in-the-gated-sweep`, not here.
- Pose screens whose pad is exactly K·ε land a contact on the band edge (rule 1). That is a kernel defect for CPAIR's row; `eps_term` would let k-lint say so.

## 4. Ratified text

- **PR 9460, K-stream point 4** is revised: no kind column. The text is agent-written; Ev's approval was "and the K-stream!", given in passing to a section answering Ev's question about the K stream's interface. Point 4's own aim ("k-lint reads a property, not names") is kept. Needs Ev.
- **`crates/geom-core/README.md`** gains a clause for the new door and field: new binding text, needs Ev. I found no existing README or DESIGN clause stating kinds (grepped both).
- **`docs/K-REPORT.md`, "Ruling: the ε-coupled family (rule 4)"** is unchanged in substance, but live pads no longer go to it; the 2026-11-10 addendum's routing of population A to "the rule (4) fork" is superseded. The ruling entered at commit `e63ab06e821` (2026-08-07) under the session's default git identity; I could not establish whether Ev wrote it.

## 5. Size and first step

M overall. First PR, standing alone: the door, the sample field, the column in the five CSV writers and k-lint's header, the contact rule, and `SeparatingRead::Gap` converted. That removes 541 flags per ε row. The other pad sites (about 11 read by hand in the survey) convert one at a time in their owners' crates; an unconverted one behaves as today.

## 6. Confidence

- Recommendation: **likely**.
- A per-decision kind is wrong: **sure** (verified at `classify.rs`).
- A contact should not be a finding: **likely**; it rests on the analogy with accepted zeros.
- The classify seam can carry the term to the probe sample: **likely**; I read the types, not the `Probe` recording path.
- I **rejected the framing** in part: the question "what kind of margin" should be "what ε is inside this sample's margin".

## Defects noticed, off the design

- `tools/k-lint/src/main.rs:20` says "rules 2, 3 and 5"; there is no rule 5.
- `work/instr/bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint.md` cites `crates/topo/src/boolean/separating.rs`; the file is `crates/topo/src/separating.rs`, and the margin now goes through `.zero_as_read()`.
- `separating.rs:389-391` enters the pad by `T::from_f64(2.0 * pad)` under an `owed(from-f64-sites-the-split-left-on-the-bare-door)` marker. The first PR above would clear it.
- `AMBIENT_BAND_MIN`'s doc says its guard "would have to live in the recorder"; `MarginSample::reads_sign_only` now is that, and k-lint does not use it.

## What I did not check

- I did not re-run the survey's script or its counts.
- I did not read the pose-screen sites (`EdgePairPose::Parallel`, `TouchZero`) to confirm their ε enters as a subtractable term.
- I did not read `docs/K-REPORT.md` beyond the rule (4) ruling, the roster ruling and the 2026-11-10 addendum.