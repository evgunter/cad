# EMBEDCORNER: design problem — a plane face whose width is within the band

This brief is for designer lanes. Read `docs/prompts/designer.md` in full before you start. It governs how you work and what your report contains.

## The problem

`crates/topo/src/injective.rs` decides, for a pair of cells of two faces of one finished body, that the faces are apart there. It does this by presenting each face's part of the cell and finding a separator that takes opposite strict signs on the two. See its module docs, `docs/DESIGN.md`'s `[topology.*]` clauses (the band, the levers and the three distances among them), and the crate README under `crates/topo/`.

PR 9056 (merged 2026-12-13, `embedcorner/strip-middle`) built a presentation for the middle of a thin plane face: a cell holding two of the face's line edges with no common end is read as the strip between them, `along` the one edge and capped at the other. The cap's lean and rise are decided at `SELF_INTERSECTION_CORNER` before the cell may read `Vacuous`. On the corner bodies it was built for, that arm took a 9-face ask from `Budget(Pairs)` to `Embedded`.

**What is left.** The arm does not move the tight rim's witness. That body is a fillet's tight rim whose thin face is `1e-8` wide, which is Kε at the witness tolerance. Its cap's rise is never decided past the band, so the arm refuses at the rise on every cell (65,061 to 65,111 times per ask). The walk halves the strip along its length until the pair budget runs out: `Budget(Pairs)` on `1v1`/`3v1`.

- The gate's tiers admit the body; its test name says it is the worst admitted obliquity.
- The row's own note: "That is a width below the presentation's reading, not a presentation's absence."

The row is `work/embedcorner/a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget.md`. Read it in full, especially "Built and measured" and "What is left". It stays open, at P1, on this remainder.

**What needs deciding:**
- What the kernel should answer for a finished body with a plane face whose width (or other extent) is within the band. That covers whether the embedding question can and should certify it, and what it may assume or must decide to do so. If it should not certify it, say where and how the body is answered instead.
- Whether this is one instance of a wider class: a face, or a feature of a face, narrower than the band. If it is, what governs the class.
- Which parts of the answer are implementation the orchestrator can dispatch, and which change or extend ratified text and are therefore Ev's.

The row's "What a fix needs" is its filer's note, not a settled option.

## Witnesses

- `sweep` `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner` (`crates/sweep/tests/review_fillet_h6_r1_probes.rs`).
- `sweep` `fillet_h6_cap_rim::print_the_arm_at_a_small_k` (2 asks).
- `sweep` `review_blend_k_rk_probes::print_rk_probe`: 7 asks at the cap's rise on `1v1`/`3v1`.
- The measuring instrument is `embedcorner/strip-middle-measure`: EMBEDWALK's log-and-pass hook, with a count of the arm's exits by line, measurement only. The row gives the runs.

## Related rows (read; not in scope unless your answer says they are one with this)

- `work/embedcorner/a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation.md` (P2): the conic-tip strips, where both long sides are shared.
- `work/embedwalk/a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk.md` (P3): two faces Kε apart that share nothing.
- `work/embedwalk/two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor.md`.
- The closed `embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width` row: the first strip arm and why it was removed.

## Where to look

- `injective.rs`: `present_plane`'s `[e1, e2]` arm and `capped`, `Unpresented`, `SELF_INTERSECTION_CORNER` and `SELF_INTERSECTION_SPAN`, and how other readings treat an in-band decision.
- The walk and its budgets: `crates/topo/src/clearance.rs`.
- How tier 3 and the gate treat in-band extents elsewhere: sliver faces, short edges, and the `[topology.tiers]` clauses with Ev's rulings on them.
- DESIGN's band clauses and any ratified statement of what a refusal at the band means for a valid body.

## Mechanics

- You run in your own cloud session, read-only: no branch, no PR, no push.
- You may build and run tests to check a premise. Run builds in the foreground, and launch any job longer than 600 s `setsid`-detached, then poll it.
- Your report is your final message: at most 150 lines, with the two sections `designer.md` specifies.
- Do not name your model.
