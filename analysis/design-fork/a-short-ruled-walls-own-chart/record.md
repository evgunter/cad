# Design fork: a short-ruled wall's own chart (EMBEDWALK)

- **Row:** `work/embedwalk/a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band.md` (P1). The fork is the row's `Budget(Pairs)` residue.
- **Protocol:** `e4f7f90fbd` (docs/DESIGN-FORK-PROTOCOL.md).
- **Draws** (2026-12-16T00:55Z, `/dev/urandom`):
  - Byte 1 is **40**, under 86, so the arm is **three designers**.
  - Byte 2 is **248** (not 255, so no redraw). 248 mod 3 = 2, so **Fable is C**, and the two Opus designers are A and B. A is the first Opus brief dispatched and B the second.
- **Mapping** (sealed here, never on the `[ev]` PR before Ev decides):
  - A: Opus 5.5 (`claude-opus-5-5`);
  - B: Opus 5.5 (`claude-opus-5-5`);
  - C: Fable 5.2 (`claude-fable-5-2`).

  The models are as configured at dispatch.
- **Dispatch:** concurrent, with one problem statement (`brief.txt` beside this file), differing only in label and workspace.

## First reports (as delivered: `A-1.md`, `B-1.md`, `C-1.md`)

| | answer | argument | confidence | rejected the framing | ratified text changed |
|---|---|---|---|---|---|
| A | On a monotone failure, the arm names the axis to halve (the Jacobian's largest variation, in its own frame) through `Refine { axis }`. The geometric rules stay as defaults. Smaller: certify one face's chart-apart pair by monotone over the hull. | A split exists to make the failed certificate succeed, so that certificate chooses the cut. | cause: sure; the rule: likely | yes: the face is not thinner than the band; the chart is anisotropic and regular; the collapsed side is a separate question, sharing only the cut | none |
| B | Key `split_axis`'s collapse reading to the chart's singular set (`chart_singularity::singular_points`), per cell, not to an 8× speed ratio. Off the singular set, cut on metres. Do not build the hull reading. | One source of truth: tier 3 already places the collapses; the ratio re-infers one heuristically and wrongly. | cause: sure; the rule: likely; cost elsewhere unmeasured | yes, as A | none |
| C | Replace the 8× fallback's stand-in with the monotone arm's own margin, choosing the axis whose halves read better. No thin-face concept. File the hull reading (E7) as a row; do not build it now. | The certificate already exists; the heuristic guesses what it needs. | cause: sure; the form: unsure | yes, as A | none (E7 only under the hull option) |

- **Agreement:**
  - the cause: `split_axis`'s collapse reading cuts `v` at the pinch;
  - the layer: the walk's cut in `topo`, with nothing at the loft door and no change to `monotone`'s frame;
  - not one question with the collapsed side;
  - no ratified text changed;
  - all measured 21 of 21 `Embedded` at the default ε.
- **Disagreement:** the cut's rule (the failed certificate names the axis, A and C; or the collapse keyed to the singular set, B), and the hull reading (build it, A; do not, B and C).
- **Off the question, routed:** at ε 1e-12 the 12 tilted elbows then refuse `Departure` on cap `1v1` against wall `6v1` at `Edge(12v1)`. B shows main has the same refusal behind the self pair's budget (49694064750).

## Reconciliation, round 1 (2026-12-16)

Each designer was shown the other two first reports (`A-1.md`, `B-1.md`, `C-1.md`) and asked three things: do the cut rules compete or compose; should the hull reading be built; is anything here a question for Ev. No new probes were run.

- **What moved:**
  - A and C both moved to B's framing. "Collapse" should read the chart's singular set, which tier 3 already places, not an 8× speed ratio. B's M1 (the collapse reading off) gives the same receipts as both of their axis rules.
  - B moved to A's: a certificate that names its axis is a complement for other rows (the spring, CLEAR's retest row), not for this one.
  - A dropped the hull reading.
- **Converged final state:**
  - The default cut keeps the turn rule first.
  - Its collapse reading (the relative rule) applies only where the cell meets the chart's singular set (`chart_singularity::singular_points`), keyed per cell.
  - Everywhere else the cut is by metres at the centre. The 8× ratio goes.
- **Not built now:**
  - a certificate that fails naming its axis through `Refine`: in A and C's view a separate row, in B's part of the final state but unmeasured;
  - the hull reading, which all three now say not to build; it becomes a row naming the fixture that would need it.
- **Ev:** all three say no ratified text changes and an axis choice decides no verdict, so nothing goes to Ev. Under rule 1 this is not a fork row (no `[ev]` PR); the orchestrator takes it as an implementation decision and logs it.
- **Routed:**
  - the ε 1e-12 cap-against-wall `Departure` on the tilted elbows (`1v1`/`6v1`, `Edge(12v1)`) is pre-existing on main (49694064750, 49697183469) and gets its own row;
  - once the cut lands, re-check whether PR 8991's `joins` guard is still exercised (P3 `a-one-face-crossing-beside-a-joined-pair-…`).
