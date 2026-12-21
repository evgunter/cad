# Second fix list: an aligned pair whose area does not read is named (PR 9693), after the delta read

You are the implementer of PR 9693 (`boxfinish/same-side-overlap-undecided`). The delta read of `187089470e` is **APPROVE-WITH-FIXES**.

What held:
- the first review's MAJOR is closed for the case it showed;
- nothing it found is undone;
- separation is sound on everything the reviewer ran;
- all nine mutants are caught;
- 2,698 randomized bodies against a computed truth: no thick overlap reads clean, and no clear body is refused, outside d1's window.

This is the ONE list to act on: the orchestrator's adjudication of that read. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**, merge main, then the review's rows: `boxfinish/review-ssov-weights-seal` @ `a9f12f1f13`, a fast-forward of your head. It adds two rows:
- `a_brick_three_bands_clear_of_a_holes_rim_reads_no_overlap` is RED on your head (d1).
- `a_boxed_brick_in_a_hole_reads_apart_only_where_every_member_is` is green, and red with the separation switched off.

## Must-fix

1. **d1: an honest body clear of a hole's rim by more than the band is newly refused.**
   - A brick in the block's hole, its top in the block's top, clear of the rim by 1.05 to 3.39 escalation widths. The census holds one `CensusUndecidable{Face, Face, MayOverlap}` ("not decided: within the tolerance band…"). On main and at `b27eb98` it reads `[]`.
   - No sweep escalates there, and none reads a contact: the census's own lanes decide the two apart.
   - The separation (`in_plane::apart_in_plane`) clears two edges only past the band *and both pads* (`sweep_pad` = escalate + 2·zero each, about 3.4 widths). The region door escalates regardless of distance for a face swallowed by a hole.
   - The first fix list asked that "a pair whose faces are apart by more than the band reads no overlap". That is unmet in this window, and the body's "nothing else gains a finding" has a class it did not sample.
   - Fix it so that a pair apart by more than the band reads no overlap. The review names three widths that now mean "apart" for one pair (S2): the band for the sweeps, 2 pads (2.4 widths) for the box prefilter, and band + 2 pads (3.4) for the separation. Say which width "apart" is after your fix and why the others differ, or make them one.
   - The reviewer's row goes green. Re-run the reviewer's gap scan shape (a brick at several gaps from a hole's rim and beside a block, at `f64` and over a box) and give the table.
2. **d2: the hole deduction's rejection reads as a meeting in the band.**
   - `AreaUnread::of` maps every `Region(Escalated(_))` to `Meeting`. On a swallowed face the payload is `Rejection{sign: Negative|Zero, passes: Positive}` from `chart_region_area`. That is the conservative ring deduction, which `chart_region`'s own row (`a_swallowed_overlap_refuses_its_decided_negative_area_at_both_lanes`) calls "never an in-band reading".
   - Its text ("…within the tolerance band… Recourse: move one of them clear… or onto it") is false for it: the plug set exactly *is* onto the rim, and three bands clear *is* clear.
   - Give that rejection its own cause in the one classifier, with a text that says what the door could not read and a recourse that holds.
   - d1 and the plug's naming both hang on this cause, so decide them together. The plug set exactly in the hole is in band. The first fix list said naming it is right, and it should stay named, or be named by a finding that says so. If your answer unnames it, show that another finding names that body and say which.
3. **d3: the judgement call stands, with its argument stated and its residue filed.**
   - The call: `ThinInBand`, `Unbuilt` and typed `Region` causes are named only where a cell escalates.
   - For `ThinInBand` the reviewer finds a proof: `thin_overlap` bounds the slab by the band from the vertex spans, so the pair cannot hide a thicker overlap.
   - For `Unbuilt` and typed `Region` the code's own reason is `MayOverlap`. What keeps them from "no overlap" is not the pair but arm 2's completeness for line-bounded faces and arm 1's for arcs, exactly as on main. The reviewer could not build a defeating body, and neither randomized family ever produced those two causes. So the split rests on your two honest rows' measurement, not on a property of the causes.
   - I accept the call: it is no regression from main, and naming them refuses two honest bodies.
   - Do three things:
     - State that argument in the arm's doc and the body: arm 2's completeness for line-bounded faces, arm 1's for arcs, with the declared-only hole already filed on ATREST.
     - File a BOXFINISH row (P2): an `Unbuilt` or typed-`Region` unread pair is not named alone, and its silence rests on the other arms' completeness rather than on the pair. Include the reviewer's numbers and what would close it.
     - Check that the README paragraph you wrote into the companion-table page states the rule as the code does, with no more certainty than the argument.
4. **d4: a pair named alone does not block.**
   - The naming loop runs after arm 2 (`census_with`), so a pair named alone is not among the standing findings `blocks` reads. The README's "a `MayOverlap` finding blocks them" is not true of it.
   - Make the text and the code agree. Either the pair named alone is a standing finding (preferred, if `blocks` should hold for it), or the README says which findings block. Say which and why.

## Fixes

5. **S1:** `flush_pairs` still spells the three-way `InteriorsUnread` mapping to text and reason by hand, for `shared_edge_run`'s `Err`, twenty lines above its call to the one classifier. Route it through `AreaUnread::of` and `area_unread_finding`.
6. **d5: the census panics on 2 of 1,200 posed bodies.** The panic is `placed` → `held.check`: "a point held on its face's carrier (constructed as the touch of a confirmed pair's cells) reads Err(Indeterminate{margin 1.0000000614e-9, predicate held_on_carrier})", on a face offset by exactly `eps` at a generic pose. The review's posed family can reproduce it; ask the reviewer for the seed if you need it.
   - Run it on main.
   - File a row for it: P1, since an input that panics is a loud-failure defect. File it under the program whose ground `held.check` is (grep `work/`); BOXFINISH if none claims it. Include the fixture.
   - Do not fix it in this PR unless it is this PR's.

When done:
- push;
- report the head, the gap table from item 1, the cause and text item 2 gives the swallowed rejection, what you did for item 4, and what you filed;
- confirm the reviewer's two rows are green.

I then read the delta myself.
