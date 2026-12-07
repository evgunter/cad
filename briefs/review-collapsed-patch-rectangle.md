# Review: PR 8731, embedchart/collapsed-patch-rectangle (the whole-patch Collapsed guard reads the one list)

PR https://github.com/evgunter/cad/pull/8731, head 4836afd4f4. Row: `work/embedchart/a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle.md`.
Measure: `origin/embedchart/collapsed-patch-rectangle-measure` (CPR_SKIP_SELF, CPR_TRACE, CPR_GUARD).
Discipline: `briefs/review-common.md` here, and `docs/prompts/reviewer-style-lane.md` on main. You are the only reviewer.

## The change (the lane's account; verify it)

- **The trace:** with the self-pair's `CollapsedChart` let through, the f64 pinned corner's two-face pairs at V (1,489 of them) all `Split`, and none certified. Every wall piece is `whole=false` (trimmed), so the row's whole-patch branch is never read.
- **The fix:** `present_chart_in` refuses `Unpresented::Collapsed` on a whole patch at any vertex of `Boundary::collapsed()` that the cell holds, instead of only at a null edge.
- **What moved:** nothing. The tour shows 0 guard fires over 33,260 whole pieces.
- **The new row:** `a_whole_patch_is_not_presented_at_its_placed_collapsed_side`, a fan fixture, red under three mutants.

## Attack

1. **Soundness argument (1): "whole ∧ placed collapse is unreachable".** Check `iso_bounded_domain`'s closure requirement. Does a collapsed side with no edge really break the chain? Could a loop pass the collapsed side through a zero-length edge, or one whose image is V? Its two named premises (no valid edge has a certified point image; one row per half-edge): are they enforced anywhere, by a validator or by tier 3? Name the site, or say "unenforced".
2. **Soundness argument (2): "if reached, enclosures stay unsigned".** The lane did not walk `tied_apart` or the pencil line by line. Walk them. Can either sign a pair at a collapsed V on a NURBS whole patch?
3. **The guard.**
   - `piece.holds(v)` for v in `collapsed()`: is this the right test on a whole patch?
   - For null edges, is it truly the same rule as before (the lane says `Local::of` reaches a null edge exactly where it reaches one of its ends)?
   - Run the old rows that pinned the null-edge refusal.
4. **The fixture row.** Does it document that it builds a state production does not reach? It should, per the orchestrator's instruction.
5. **The trace's coverage.** Only the f64 pinned corner as built was traced; the lune and the other poses were not. Is that enough for the claim "no false certificate"? If you can run one more pose or the lune with CPR_SKIP_SELF in reasonable time (release profile), do.
6. **Census and CI.** Endpoint census +0, and gate ok. `closure` was still running at the lane's report: check it now.

Push probes to `embedchart/collapsed-patch-rectangle-review`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE, each marked DEMONSTRATED or BY-INSPECTION.
