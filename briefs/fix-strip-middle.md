# EMBEDCORNER: fix pass for strip-middle (PR 9056)

The review of `2d27a15e6d` is APPROVE-WITH-FIXES, with no MAJOR. Its report is `review/strip-middle.md` on `origin/embedcorner/review-strip-middle` (`2ae3c6957b`), with a probe and a mutant patch beside it. Read it in full. Below is the orchestrator's adjudication.

`docs/prompts/implementer-discipline.md` still governs. Use foreground builds only, default identity, no trailers, and push after each step.

## TAKEN

1. **MINOR 1: the body pin.** `no_body_of_the_corner_spends_the_pair_budget_just_under_its_offer` collects only `Budget(Pairs)`. Make it assert each ask's verdict as measured:
   - the 9-face ask `Embedded`;
   - the two 12-face asks `Budget(Depth{40})`, on the pairs you traced.
   
   A wrong `Embedded`, a `Crosses` or a moved refusal then goes red.
2. **MINOR 2 + style 1 + style 2: the middle fuzz.**
   - Scale `holds`' containment slack to the strip's width (or the band), not `1e-7` frame units. Then a cap forced to height zero reds every presented cell.
   - Sample `Vacuous` cells often enough to test them; the reviewer saw 10 of about 7,700.
   - Share `holds` with the end fuzz rather than copying it. Look for a third copy among the `…_at_random` rows.
   - The fuzz's doc must say what it reds. If it does not red the lean and rise mutants, say so; better still, make it red them.
3. **MINOR 3: trace the two tilted-plane `print_rk_probe` asks** (`1v1/3v1` → `1v1/2v1`) with the measurement hook. Say what the arm does there: 672 exits at the lean, and where the rest of the budget goes. If the cause is not the arm's own cost, file a row for it.
4. **NOTE 1: ask the cap's span over the reach**, as the base asks `inside`, so the cap no longer rests on two clearance predicates agreeing. The reviewer measured them disagreeing by up to 6.9e-15 m. Then cut the argument block's comment (style 5) to what the code now enforces.
5. **Style 4: `capped`'s height.** Its two callers treat an uncertified height differently: the end treats it as no cap, the middle refuses at the rise. Put that in the type, so that a caller cannot read an uncertified height as a certified one, rather than in a comment.
6. **Style 3.** Rename `lines_not_of_one_convex_end_are_local`, since its last block now asserts a presented strip.
7. **Style 8.** The body pin's budgets (`65_536`, the default depth) come from the gate's own constants, not literals.
8. **Style 7.** Move the strip body pin to a file named for it, or say in the PR body why it stays beside the corner's sectors.
9. **Style 6.** With neither edge shared, the base is `e1` by index order. Choose it by geometry (say which and why), or argue in the PR body that the choice is immaterial to soundness and cost.
10. **Style 9: file a row for the class.** No guard catches a new `Vacuous` return added to `present_plane` or `present_chart` ahead of the convexity decision; the sweep table is a hand-kept list. File it on `work/embedcorner/` (P3), with the shape and one way to make it structural, such as a `Vacuous` that can be built only from a decided convexity.
11. **NOTE 4 and style 11: text.**
    - The PR body: the strips are 0.5 − 2 × 0.249 = 0.002 wide, from the fixture.
    - The strip row: set it back to `open`, and re-title it to the remainder (the tight rim's in-band strip), keeping the "Built and measured" section.

## ARGUED DOWN / NOTED

- **NOTE 3** (a cell wholly past the cap is presented, not `Vacuous`): sound. A cost, not a defect; your call.
- **NOTE 5** (the argument assumes a simple loop, decided over the reach): every arm rests on that premise, and tier 3 refuses a self-crossing loop first. Not this unit's.
- **Style 10** (the census roster's sentence grows per unit): noted for the census's owner. No change.
- **NOTE 2** (the brief's premise on the rk move): the orchestrator's error; noted.

## Then

Push, wait for `gate ok`, run the endpoint census on the merge with main, and report the new head with a line per item. The slow set for the bracket's file runs on this PR again; expect about an hour.
