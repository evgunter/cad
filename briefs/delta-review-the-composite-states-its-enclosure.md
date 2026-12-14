# Delta review brief: the ring composite states a bracket that encloses its root (PR 9147), after the fix pass and the F1 build

**Read `docs/prompts/reviewer-style-lane.md` in full**, and `briefs/reviewer-common.md`. Both bind this review as they did the first.

You reviewed PR 9147 at the frozen head `4c9c76dfddd8e5600e7020c5236ff764ce374d35`. Since then:
1. **A fix pass** ran off the adjudicated union of both first reviews: `briefs/fix-the-composite-states-its-enclosure.md`, which carries the rulings and both reports.
2. **A design fork** settled how a searched root stands at `f64` (F1). The build is `briefs/f1-build-the-composite-places-a-shallow-root.md`. The sentence put to Ev is `[ev]` PR 9181, still open; read its body and comments.
3. **The F1 build:**
   - each crossing is posed by `L ÷ s` against the session box;
   - a steep root gets the adjacent-float bracket;
   - a shallow root gets a band bracket whose ends are decided past the band.

   Three rulings were made while it was built, all in the PR body's F1 section:
   - (a) the pose governs only rounded signs (`ScalarLanes::ROUNDED`), and Interval keeps its proved bracket;
   - (b) a steep `f64` row asserts the exact root within `16·u·L÷s` (a registered test oracle), not exact containment;
   - (c) a long band bracket inside the span that the end reading refuses by its reach is accepted as `Unsettled(Reach)`, and a P2 row states the question.

**The delta's frozen head:** `ad27299cdd1c8c3483d4d15a6ccc03614a7d82a7`. Review the whole unit at this head, not only the delta, and read the delta against your first frozen head. The PR body is the author's account.

## Claims to falsify

1. **Every first-round finding is fixed as ruled.** For each item in the fix brief, confirm it at this head with evidence (a row, a mutant, a reading), or say why not. Your own findings first, then the other report's.
2. **A shallow bracket encloses the model's exact root at `f64`, at every ε row.** Use an exact oracle (rational arithmetic on the model's own `f64` data), at sines down to 1e-6 and below and at ε 1e-12. That is the regime where the first round measured the stored root bands from the model's root. Find a shallow case whose bracket misses.
3. **The steep oracle is a sound majorant.** Is `16·u·L÷s` an upper bound on how far a steep `f64` stored root stands from the exact root, for every steep case the pose admits? Find a steep case past it, or argue why none exists. Also check that "steep" is decided as the 9181 sentence says.
4. **The pose reads one reach and runs only where it should.**
   - `L` and `s` are what the 9181 sentence says, and the reach is read only through `Tol::rounding_reach` / `Tolerance::rounding_reach`, with no site stating its own.
   - `ScalarLanes::ROUNDED` is sealed and true only for rounded scalars.
   - No Interval row reads worse than at your first frozen head.
   - A dual takes the plain run's branches (DL1).
5. **Every moved row reads what the model's root does, and nothing else moved.** That covers:
   - the five F1 rows;
   - `long_band_bracket_refuses_reach`;
   - the arc_held gap → straddle;
   - and every row the body lists.

   Check each against an independent oracle, not the body's prose. Test the body's claim that the tour is byte-identical to the pre-F1 merge, and measure for refusals that moved where no row reaches.
6. **`own_place` can never read `End` on a `Joined` meeting** (the trace in the body). Falsify it with a meeting `cross` itself joins.
7. **Gates, prose, cost.**
   - The bare-rounding tsv registration.
   - Docs in the present tense, saying what is true.
   - The fast-set cost of new rows.
   - Every new row can go red: name the mutant.

## Context the PR does not carry

- **Stacked PRs.** PRs 9200 (the solved-value door) and 9176 (a leg's section side) stack on this branch. 9203 (one foot on a carrier) takes the same posing.
- **Known reds on main.** Hosted `gate ok` has been red on main's slow set, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, which is GREEN's open row. The rocker and klein_bulb tour diffs came from main, not from F1, by the author's measurement. That claim is part of claim 5.

## Your label and isolation

- Your prompt names your label. Commit any rows to your existing rows branch `scalar/review-composite-<label>` and push.
- Until your report is delivered:
  - do not read the other label's rows branch;
  - do not read any PR comment on 9147 dated after this brief's commit;
  - do not read `analysis/` branches or `scalar/orchestrator`.
- If you glimpse any of them, say so.
- Report by `send_message` to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF`, in the first round's shape:
  - verdict on the ladder;
  - MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION;
  - claims held or falsified;
  - a `## Style` section;
  - what you executed and what you did not.
- Name no model. Commits carry no Co-Authored-By trailer.
