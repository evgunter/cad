# Review brief: PR 9249, a refused end's window holds the root it refuses

- Unit row: `work/scalar/a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span.md`.
- Implementer brief: `briefs/a-past-the-end-window-holds-its-root.md` on `scalar/briefs`.
- PR 9249, branch `scalar/a-past-the-end-window-holds-its-root`, FROZEN HEAD `e84f3d66954cff7936243d7e128c7c792ad4a141`. It targets `main` and has main merged in, so the review is of `git diff origin/main...e84f3d66954`. The PR body is the author's account.
- Tier: SINGLE, FULL.
- Ratified text:
  - DL5.2, with `[ev]` 8145 and 9134: a searched value is admitted inside the enclosure its search proved, and a reader decides for every candidate.
  - DUAL-DESIGN DL1.
  - DESIGN `[simple.conditioned]`.
  - The `geom-core` README's "Float rounding".
- Rows go on your own branch `scalar/review-end-window`, pushed. Your commits carry no trailers, and your report names no model.
- **Hosted CI on the frozen head was still running at dispatch.** Read its result when it lands, and say which jobs you relied on.

## Context the PR does not carry

- **PR 9241** (a kept crossing is placed along a leg with its reach) is in a fix pass on the same arm. Its first reviews found that a crossing `near_end` reads as the end's own meeting hands on a reach of zero (`Meeting::End`, then `Bracket::End`, then `reach_of` gives `Some(0)`). This PR changes `Meeting::End(t)` to `Meeting::End(t, run)`.
  - The orchestrator has asked 9241 to stack on this PR and take that run as the end meeting's reach, rather than build a second spelling of it.
  - So claim 3 below matters beyond this unit: is the run a sound bound on where the model's crossing can stand, for every arm that builds an `End`?
- **`[ev]` PR 9181** (where a searched root stands at `f64`) is open. Do not read its comments dated after this brief's commit. Its outcome does not change what this unit must hold: a refusal's window holds every root of the run it refuses.

## Claims to falsify

1. **Every refusal window the composite walk reports holds every root of the run it refuses.** The PR measures r1's `ulp-start torus` carrier (a ring of 100 × 0.1, sine 1e-2) from 80 float steps.
   - Build your own fixtures with an exact oracle:
     - other carriers and sines down to 1e-5;
     - the stop end as well as the start;
     - a crossing the form's rounding moves across the end;
     - an end at a knot;
     - ε 1e-9, 1e-12 and 2e-13;
     - `f64`, `Interval` and a dual.
   - Find a refusal whose window misses a root of the span.
2. **`end_run` is the end's run and nothing else.** `end_run(piece, at_start, read)` runs from the end to where `f` is decided past the band (`near_run`). Is it ever:
   - shorter than the stretch the end's reading stands for;
   - cut short by the piece's own end where the root lies on the next piece;
   - longer than the span?
   The body measures about 1,010–1,018 bands (≈ K ÷ sine). Check that figure, and say what it costs a reader.
3. **`Meeting::End(t, run)`: every arm that builds it states a run that holds the model's crossing.** That includes `near_end`'s `BRACKET_SIDE | BRACKET_BAND` arm, where the end reads ON with no bracket.
   - Is the run a bound fit to be read as the end meeting's reach?
   - Check `settle`'s two refusals over the run (crease, and `ROOT_ON` in the gap): they refuse over the run, where they refused over `(t, t)`.
4. **The readers stay right with the wider window.**
   - `window_at_an_end`, moved to `geom_brep::curve_face` unchanged: does it still read a window that genuinely sits at an end as that end's meeting, and never one that reaches inside the span? The body notes that a window whose far end's chord reads in the band's gap is read as the end's. Find a run that short which holds a root inside the span.
   - `region::landings`, the `EdgeOverLeg` × `Escalated` arm, now gated on `window_at_an_end`: is setting the path aside on the window's margin the right reading? Build a region leg whose composite end refuses, which the author could not.
   - `face_reading`'s `window_off_face`: wider is said to be the safe direction. Is it, or does a wider window now set aside a face the old one placed, at a cost the body does not list?
   - `reduce.rs`' `owned` is said never to read a composite window. Check it.
5. **What moved is what the body says.** The body claims `cross`'s verdict moved on no fixture (0 of 2,820 at each ε) and only window extents moved. Test that with your own differential at head and base, beyond r1's dump:
   - the topo booleans that read composite windows;
   - the sweep crate;
   - the python suite where it reaches a spline crossing near an end.
   Report any user-visible verdict that moved.
6. **The rows can go red.** Re-run `COMPOSITE_END_WINDOW_MUTANT`. Then write one mutant of your own per reader the PR gates (the `landings` gate, `settle`'s two refusals) and say which row reds it. A mutant that stays green is a finding.
7. **The sweep.** The body lists every window the walk builds, and names its blind spot: a point in disguise, such as a bracket's `ends()` on `Bracket::End`. Look past both passes for a refusal window narrower than what it refuses, in `walk.rs`, `cross.rs`, `roots.rs` and their callers.
8. **The deviations.** The window is the end's run, not the reach about the end, and the stop-side no-loss row is dropped. Are both sound?

Point the style lane at:
- `window_at_an_end`'s new home and its two callers;
- `Meeting::End`'s new field against `Bracket::End`: one fact in two places?
