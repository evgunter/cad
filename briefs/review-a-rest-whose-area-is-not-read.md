# Review: a rest whose shared area is not read (P0)

Common brief: `briefs/reviewer-common.md`. Implementer's brief: `briefs/a-rest-whose-area-is-not-read.md`. Row: `work/scalar/a-rest-whose-area-is-not-read-finishes-with-no-finding.md`. Size M, a single full review. **The PR number, the frozen head and the merge base are in your prompt.** The code is `crates/topo/src/census.rs` (`opposed_area`, `planar_face_pairs`, `confirm_patch`, `rests_over_area`) and `crates/topo/src/chart_region.rs` (the certificate of a point in both faces). Ratified: DESIGN `[failure]`, "A cap decides whether there is an answer, never which"; DESIGN `[topology.records]`, "Touching is always recorded" and "a meeting with no record is never blessed".

**What was wrong.** Two bars at rest across each other finished with no record of the shared faces and no finding, when the faces had too many segments or an arc. A union then built one solid with the seat left inside it as a crack.

## Claims to falsify

1. **No opposed pair on one decided carrier finishes in silence.** Each is a record of the face pair, a finding that names it, or two faces decided apart. Follow every arm of `OpposedArea` to its reader. Then try the pairs that are easy to lose: a decided carrier in one order and not in the other, a face with holes, a pair whose shared part is an island in a hole, two shared parts, and two faces of one solid.
2. **A witness is a proof.** A point that is certified `In` both faces has a disc about it that is in both. Is the certificate spelled once, and does it say so for faces with arcs and with holes, for a point near a carrier that is only nearly shared, and at `Interval`? Look for a pair that meets along an edge or at a point only, and is recorded as an area.
3. **The steps pick nothing.** They halve from the smaller face's size to the band. Any certified point gives the same record, so a cap or the order of the candidates never changes an answer, only whether there is one. Find a wide shared area that no step certifies: a thin crescent, a comb, a sector whose wide part lies off the bisector, a meeting at a corner of many edges. What the user reads then is the region door's refusal, and it should tell them something they can do.
4. **Mint and confirm agree.** What `opposed_area` records, `confirm_patch` confirms, in both orders, after a rigid motion, after a round trip through STEP, and at another ε. A pair that a record names and that is **not certified** refuses with the region door's words, and not as a stale record.
5. **The boss test's change is the rule applied.** The round boss was declared by three vertices on the plate. Now its face pair is declared **beside** them: the pair with the joints passes, the joints alone refuse and name the pair, and the pair alone refuses on the boss's walls (cleared by `planar_face_bridged`, which rests on the joints and is not changed). The square boss declared by its corners alone was refused before this PR: run it on the base. Read the PR body's section on Ev's decision 2 in PR 3422, and that PR. If you think that this does wait for Ev, say so, with the sentence that it rests on.
6. **What the operations mint**: a union of a boss and a plate that only touch, and an assembly of two solids. Each holds the face pair, and what each says is confirmed again after an edit.
7. **The crack is gone**: the two bars at 64, 67 and 84 segments, at rest and united, and the three tools with true arcs. 150 faces for 148 was the wrong answer.
8. **What is left is filed**: an operation cannot see that its operand has an unread contact. Take one such body through a union, and say whether the result is wrong, refused or right. If it is wrong and silent, say so in your first line.
9. **Who refuses that did not**: the lane counted one fast test (the boss). Look for everyday bodies beyond the suites: a gear on a shaft's shoulder, a flanged pipe on a plate with bolt holes, text standing on a face, two fluted columns end to end.
10. **The time.** Every opposed pair now runs a search. Compare the census's time on the largest assembly in the fast sets, on both trees.

## Style lane

As the common brief. `census.rs` is long: does the new function sit where a reader looks for it, and do the comments on `opposed_area` and F71 still say what is true?

## Running things

The PR's rows, then `m5_pr9_boss_union` and the census's rows in `topo` and `sweep`, then your own bodies. The review of PR 10977 left a probe that builds the bars and the tools with arcs: `briefs/reports/review-pr-10977-probe.rs`. The fast sets run in the lane, so do not repeat them. `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, a target directory for each worktree. ε by `CAD_TOLERANCE_EPS`; 1.37e-12 is the least admitted. Start long runs in the background and end the turn, so that messages reach you.

Added 2026-12-25: a confirmed arc seat hides its touches from the census's first arm, which made that arm search for gaps that it used to skip. Three rows went red for it and were mended. Compare the findings of bodies with an arc seat on the two trees, over a box and at rest on a larger face. That a **union** of such a body still builds a crack is known, and is a second PR's (`briefs/an-op-joins-two-pieces-that-may-lie-on-each-other.md`).
