# Unit: a spent bound picks nothing unless its docs say that it is part of the construction

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, the section **"What the reading finds"** (the start of its unit 6). Read the row whole. Text: `docs/DESIGN.md` `[failure]`, "A cap decides whether there is an answer, never which", with its *Not yet*; its reasons are in PR 10010's body and comments. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-spent-bound-picks-nothing` from `origin/main`. PR 10551 did the same for the first fifteen bounds: read its body for the form.

**The rule.** Raising a cap can turn a refusal into an answer or narrow an enclosure, and can do nothing else. A bound whose spending picks a value, a route or a construction is part of the construction: its docs say so, in the one phrase, and nobody scales it.

**Why now.** The work factor will reach more questions one day. Whoever hands it to them goes by the docs of each bound, and about thirty of them say nothing, or the wrong thing. No input is known at which one picks. So this unit is mostly reading, and its worth is that each answer is right.

## What to do

Take each site that "What the reading finds" names, but for those below. For each, **follow what happens when it is spent, up to the caller that decides something**: what is built, stored, reported or refused there. Ask first why the bound is as it is: `git log -S` on its name, and the tracker. Then it gets one of these ends:

1. **Part of the construction.** The docs say so in the phrase, and say what spending it picks. Its constant is its own: where a cap reads the same constant, it is split, at today's value.
2. **A cap.** Spending it refuses, or leaves a wider enclosure, and nothing downstream is built or answered differently for it. The docs say which. The refusal names it with the token (`geom_core::work`, `Allowed::fixed`) where that takes no new signature.
3. **It picks, and should not.** The choice is made before the work is spent, or the spent bound refuses. **An input that builds today and refuses after your change is a stop: tell me first.**
4. **It cannot be spent.** Say what proves it.

"Another report" is the hardest group: a question left undecided is fine, and one that is *answered* otherwise is not. Follow each to the word that the user reads. Where a larger bound could turn an answer into a refusal, that is the rule broken, whatever the group.

Then the three that main has added since the list was made, `NEAREST_STEPS` (`topo/src/clearance.rs`), `PAIR_VISITS` and `WINDOW_VISITS` (`topo/src/spline_trim/loops.rs`), and any other since `101e25b51`: search the diff for new constants that bound a loop.

Put the outcome on the row, one line a site, in place of the section's list. Correct DESIGN's *Not yet* to what is left, if anything is.

## Not in it

- `ruling.rs`, `clearance.rs` (its engine; `NEAREST_STEPS` is yours to read), `drive.rs` and the image's rounds: PR 10672, in its fix pass, which merges soon. It visits each consumer of the types that it changed, `certify.rs` and `step-import` among them. `FOLLOW_HALVINGS` is yours.
- `spline_trim`'s `CHART_RUNGS`, `AREA_PIECES`, `TILE_READS` and `Tiling`: they go with `scalar/a-spline-faces-side-is-read-at-a-point`.
- The symbolic tier's own caps: `work/sym/coefficient-ring-width-is-not-monotone-in-reach.md`. Its `BUDGET` through `proves_zero` is yours: does another spelling of a direction at `Sym` build another body?
- The factor: no signature takes a `WorkAllowance` here. A floor for a walk that has none (unit 5).

## Checks

- A mutant or a run for what you claim can or cannot happen, where reading is not enough. The switch of `scalar/cap-switch-scratch` scales 177 bounds by name: run it at half, and lower, on the sites whose class you are unsure of, to see one pick. A bound that no run spends is said to be read and not run.
- Behaviour should not move at all, except under end 3. Say how you know.
- A refusal that says something new: visit **every consumer, those that swallow it in a catch-all included**. PR 10672 missed one so, and an import told a spent search as a construction that is not written.

Letter M, tier SINGLE. If the reading shows that a site needs a design, leave it, write what you found on the row, and go on with the others.
