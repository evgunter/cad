# EMBEDCORNER: fix pass for coincident-tie-to-gate (PR 8844)

Both reviews of the frozen head `313c60c87b` are in. Both are APPROVE-WITH-FIXES with no MAJOR:
- R1: `review/coincident-tie-to-gate-R1.md` on `origin/embedcorner/review-coincident-tie-to-gate-R1`; probes on `-R1-probes` (`6956c1e747`).
- R2: `review/coincident-tie-to-gate-R2.md` on `origin/embedcorner/review-coincident-tie-to-gate-R2`; probes on `-R2-probes` (`16dcdd824b`).

Read both reports in full. Below is the orchestrator's adjudication of their union. Reviewer ids are in brackets.

`docs/prompts/implementer-discipline.md` still governs. Use foreground builds only; launch any job over 600 s `setsid`-detached and poll it. Commit under the default identity with no trailers. Push after each coherent step.

## TAKEN — fix in this pass

1. **`Settled::SubBand` says less than it does** [R1 MINOR-1, R2 MINOR 3, R2 style 5, R1 Q2]. It takes every straight pair alike that is not read as one line, at any arm length, with its sense decided or not.
   - Rename it to say that.
   - Give it a present-tense doc, with no work-row path and no history.
   - Correct the PR body's description.
   - Re-scope `work/embedcorner/a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided.md`: keep its id, re-title it and widen its body to the decided-sense, in-band-angle pair, citing both reviewers' fixtures.
2. **Pin M10** [both, DEMONSTRATED]. Add a row from the sliver-corner prism, whichever of the two reviewers' fixtures is clearer: R2's `r2_the_in_band_corner_finishes_and_the_zero_band_corner_refuses`, or R1's probe D, η = 5e-10 / 5.5e-9 / 3e-8. It is red under M10. Close `the-tied-straight-pairs-census-line-reading-is-pinned-by-no-row`.
3. **A mover outside the table** [R2 MINOR 1, DEMONSTRATED]. The sliver-corner prism that built on main (A at 15 ε / 3°, 30 ε / 1°, 100 ε / 0.3°, 1000 ε / 0.03°) now refuses `UnrecordedContact`. Add it to the verdict table with its reason (inside the ruling; a hand-built body with no producer, which the profile door refuses `NonSimple` first), and pin it. Item 2's fixture may serve.
4. **The tier-3-only doors** [R2 MINOR 2 DEMONSTRATED, R1 NOTE-3]. `validate_geometric`, `validate_geometric_certificate`, `geometric_but_mergeable`, `geometric()` and pncad-py's `validate_geometric` now return `Ok` on an unrecorded curved coincidence that main refused.
   - Add the row to the verdict table.
   - Make each door's doc say plainly that a coincidence is the at-rest gate's, and that the tier-3 door alone does not refuse one.
5. **Hand the coincidences on beside the facts, not inside them** [R1 Q7, R2 style 1 and 2]. `Tier3Facts` is tier 3's kept facts; the handed-on list is by definition not one.
   - Return it beside the facts, so that a gate must take it and the tier-3-only doors visibly drop it, rather than a struct holding it until a convention drains it.
   - Replace the `⊔` gate's `drop(..)` comment with code or a doc that says what is true: its census finds the overlap and reports it at `Bar::Tier3` without refusing [R1 NOTE-4, R2 NOTE 2].
   - If the signature change spreads further than the touched doors, say so in the PR body and keep it.
6. **p10's pin** [R1 MINOR-3, R2 MINOR 4]. Admit the refusal only at the h it refuses at, per ε row as the lane measured. Assert that `A ∖ B` builds `Tier3Prime` at h = 1e-2 and 1e-3, and that the finding names the seam pair.
7. **`bool5r2`'s tier-3 assertion** [R1 MINOR-3, R2 style 7]. Pin what tier 3 answers there now, not a negative that `Ok` satisfies.
8. **The `settle` unit row** [R1 MINOR-3]. Its constant closure cannot go red on what `tied_vertex_errors` composes. Either make a row red when the composition is skipped, or correct its doc to say what it pins.
9. **The closed keel ring row reads no volume** [R1 MINOR-3]. Assert the volume, as the other refused → built rows do.
10. **`line_overlap`** [R1 NOTE-5 and Q1, R2 style 4 and NOTE 3].
    - Check whether it is symmetric in its two edges. R2 saw it answer differently for pairs with identical printed lengths and angle, which tier 3 hands over in arena order. If it is not symmetric, that is a defect: fix it, or call it in a canonical order and pin that.
    - Make its doc say it is meaningful only beside `same_way`.
    - Say in the PR body whether it can be `parallel_overlap`'s reading rather than a third reader of "these two lines overlap". If not, give the reason, or file a row.
11. **The census's two spellings of one finding** [R2 style 3]. `unbacked` builds `UnrecordedContact { EdgeEdgeOverlap }` by hand, witnessed at the vertex with no margin. Build it through the census's constructor if one fits, or say in the PR body why not.
12. **Pair ordering** [R1 NOTE-6]. Use one normaliser (`census::ordered`) rather than three.
13. **Fail loud on a dangling vertex key** [R1 style, `census/confirm_only.rs` witness `String::new()`].
14. **Text** [R2 MINOR 5, R1 style Q4, R2 style 6, R1 style Q3]:
    - the unit row's Closed section, to rule (a) as built;
    - the `Bar` doc's "No gate yet searches a body for a meeting its records do not state";
    - the heldrecords row `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`'s "Where the code stands", as evidence under a dated line (it is that program's row);
    - `bool5r1_probes.rs`'s module header;
    - the M7 row's `expect_err` message.
15. **Investigate and pin, or argue in the PR body:**
    - [R1 NOTE-2] Can a tied coincidence inside a recorded coplanar face pair refuse at `unbacked` where the census's face pair answers for it? Build it, or show the case unreachable.
    - [R2 NOTE 5] Can `confirm_only` put a handed-on pair's record in `no_lane`, so the pair is backed with its sides unread? If so, it should refuse or be read.
16. **The test-gap class** [R2 style 8, a half-fix by the class rule]. About 307 sites still re-finish a door's side with its records dropped. File one row for the class on `work/heldrecords/` with the grep and the hazard: a re-finished side silently loses its records once tier 3 hands a coincidence on. Say why the rest pass today.
17. **NOTE-1 [R1].** Sweep `offer_rows::every_sphere_offer_passes_just_below_it` is red on main. Find its row on GREEN's slate, or file one there. List it in the PR body's base reds.

## ARGUED DOWN

- **The endpoint census on the head merged with main** [R1 MINOR-2, R2 NOTE 1]. The red is main's (PR 8898's `corner_cut` closure). PR 8844 touches neither `injective.rs` nor the roster, and PR 9056 re-pins `injective.rs`. Do not re-pin here; if 9056 has merged when you merge main, the census is green. Say so in the PR body.
- **Arcs have no `same_way` half** [R2 NOTE 4]. The gate's reading of such a pair is still right, because they do overlap, so nothing is certified wrong. One line in `settle`'s doc saying a curved coincidence is any one-curve overlap at the vertex is enough.
- **The recourse wording** [R2 style 9]. The recourse text for a kernel recording gap is ERROR-DESIGN's, not this unit's.
- **The guard order in `settle`** [R2 style 10]. Taste; your call.

## Then

- Push, let `gate ok` go green, and re-run the endpoint census and the witness set.
- Update the PR body: the table, the mutants (M10 now red), the sweep, and the base reds.
- Report to the orchestrator: the new head, and a line per item above saying fixed, argued, or filed where.
