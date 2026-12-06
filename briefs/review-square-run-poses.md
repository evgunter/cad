# Review: PR 8575, embedchart/square-run-poses (P2)

PR https://github.com/evgunter/cad/pull/8575, head 0b1a6c9a1. Row `work/embedchart/a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored.md`. Measure branch `embedchart/square-run-poses-measure` @ 046bbdcca (TMP_SRP_OFF, `measure/embedchart-square-run-poses.md`).
Discipline: `briefs/review-common.md` on this branch, and `docs/prompts/reviewer-style-lane.md` on main.

## The change (the lane's account; verify it, do not trust it)

1. **`PastVertex::places_line` (injective.rs).** The exact-zero test on corner_extreme's step is replaced.
   - New rule: O is placed when its ends lie within vc AND O's face normal on the column certifiably leaves the strip; otherwise the old rule (leaves(step) && short_of) applies.
   - Claimed to be a strict widening, with the side read from the corner's structure: an exact zero within the reading implies the normal condition through (b) and (c). Measured: 0 of 6186 old placements are refused by the new rule.
   - Standing rulings this must keep: "no tolerance" at the corner-extreme stop, and the strip-side few-ulp miss stays REFUSED (no joint concession). The 100-out pose stays pinned refusing for exactly that reason.
2. **`Psi::gradient_norm` graph arm.** Now √(|m|² − a²/c + c(γ′ − a/c)²), with a = m·t and c = |t|²: the square completed so the slope's hull is named once.
   - It is read by sign_on, lipschitz and the second-order reader for EVERY graph separator (graph_of; EMBED and EMBEDCORNER read it).
   - Its promise must still hold: an enclosure of the true norm, at every t (axis-aligned or generic, c near 0?), at f64 and at Interval. Check the clamp at 0, NaN refusal, and whether it is intersected with the old enclosure.

## The flag to rule on

Turned, the tie bar's T∪P, P∪T and T∖P now embed. As built they still refuse, by design (the strip-side miss).
- The lane says the turned poses' newly placed stops all have a step straddling 0 and O's ends WITHIN a wider vc, so there is no miss and no concession.
- Confirm or refute this. Is a pose that embeds while its as-built twin refuses a sign of soundness (exact reading) or of a hidden concession? Find the cell-level evidence.

## What to do

- Attack soundness first. Try to make `places_line` certify a stop whose line actually crosses the strip (a near-straight convex corner with the face on the strip's side is the lane's own mutant row; try others: a reflex corner, a face normal near tangent, an Interval-wide vc).
- For `gradient_norm`, try to find an input where the new enclosure misses the true norm: generic t, tiny c, an infinite or NaN slope, negative a²/c rounding.
- Re-run the mutants the lane lists, and add one of your own for each claim no row catches.
- Check that the row edits, the filed fold-back row (`a-fold-back-reads-a-lines-column-step-by-an-exact-zero`, P3) and the re-pins say what the code does.
- Check that the injective.rs module doc stays true (no new concession is listed or needed).

Push probes to `embedchart/square-run-poses-review-<A|B>`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE.
