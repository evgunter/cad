**Branch:** `ux/unclosed-chain`. **Row (P1):** `work/ux/an-unclosed-chain-of-filleted-sides-draws-nothing.md`.

A profile written side by side with a fillet after each side draws nothing until its last step closes it, so a person writing an ordinary rounded outline works blind.

**My ruling on the row's open choice.** The preview draws what is written and nothing else:
- each side that has both ends settled by written steps is drawn as it will be;
- each fillet whose two sides are both written is drawn, and trims them;
- the last side, whose fillet is still pending, is drawn as far as its written anchor and is not trimmed;
- the pending fillet and the missing close are not drawn, and nothing is guessed in their place;
- the drawing reads as unfinished, the way the preview already marks an open path, and the pane still says what is missing.

- The ladder that decides this is `prefix_loop`, `drew_only_its_leg` and the provisional close. PR 9163 moved its home to the profile crate (`profile::path::prefix`), so the row's line numbers are old: find it by name. Extend that one ladder. Do not add a second way to draw a prefix.
- Every leg drawn keeps the step that drew it, so a click still finds its row. `every_mapped_leg_lies_on_its_own_steps_geometry` lists these cases under "draws nothing"; they move out of that list.
- Drive the whole outline step by step in the app: four sides and four fillets, one step at a time. Assert at each step what is drawn, and that no leg already drawn disappears when the next step is written, unless that step really changes it.
- Vary it: an arc between filleted sides, a fillet too big for its sides, and an outline that starts on a fillet. Where nothing can honestly be drawn, the pane says why.
- The profile crate has an owner. Run `python3 scripts/work.py territory --base origin/main` and announce any overlap in the PR body.
