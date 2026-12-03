# EMBEDCORNER: review of PR 8153, tied-interim (single FULL review)

PR 8153, branch `embedcorner/tied-interim`, **frozen head named in your dispatch**, base main.

- **Unit:** `work/embedcorner/a-cell-holding-a-tied-vertex-refuses-second-order-at-once.md`. The row
  closes on the branch.
- **Read:**
  - `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and its
    output section is owed.
  - The PR body: the record.
  - The diff, `git diff $(git merge-base origin/main <head>)...<head>`.
  - The implementer brief, `briefs/tied-interim.md` on `origin/embedcorner/briefs`.
  - The measurements on `origin/embedcorner/tied-interim-measure` (`measure/tied-interim/`).
  - The orchestrator's ruling in `work/embedcorner/log.md`, the 21:30Z and 21:58Z entries. The
    exit goes after the first-order separators and refuses only where the pair would otherwise
    split.

**Why FULL.** This is a typed refusal that reads a kept fact. It is meant to be fail-closed by
construction, and to move nothing certified. Believing both takes more than reading it.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants), and
mark it HOLDS, FALSIFIED or UNSURE with evidence.

1. **It moves nothing certified.** No census-door walk, row or tour verdict that is `Embedded`
   on main reads otherwise at the head. In particular, the 4 walks of
   `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`. If any moves, find the
   depth at which main certifies it.
2. **It fires exactly where first order fails at a cell that holds a decided tie.**
   - Not on a cell that merely might hold the vertex: it reads `near.vertices`, the ones neither
     cell's ball is decided clear of.
   - Not on a tie elsewhere on the face.
   - Not before a separator that would certify.
   - Run a mutant that moves the exit back before the separators, and one that drops the
     `near` filter. Each must red a row.
3. **It names the right vertex,** on a cell holding two vertices, one tied.
4. **Coincident lines are not a tie.** `settle`'s `StraightPair` keeps no fact, and the interim
   neither refuses nor certifies them by mistake. The coincident-line mutant reds the slit row.
5. **What moved is what the PR lists.** Each move is from a refusal (`Departure`, `Budget`, an
   `End` edge's `SecondOrder`) to `Uncertified{Vertex,SecondOrder}`, or is a pre-empted `Crosses`.
   - For the pre-empted `Crosses`, check the cause the PR states (walk order or ranking) against
     the code at its file:line.
   - Check that the issue row it files describes the class truly.
6. **The `End` arm and the tied arm compose.** 221 `End`-edge refusals now name the horn at the
   edge's end. Is the arm order deterministic? Is the vertex named the one the cell holds?
7. **Composition with PR 8142 (second-order-arm),** read as it stands at dispatch. Does its arm
   sit before this exit without a change of shape? The refusal shape must be identical. Do not
   block on 8142.
8. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `recourse_roster`;
   - `offer_rows`;
   - `square_search` (intermittent);
   - and the two inherited slow-set rows, if the PR edits `self_intersection_proves_injectivity.rs`.

   The lane reports 34 suite failures red with main + harness alone, and 3 that fail only under
   the parallel harness. Check that those are not this PR's.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-tied-interim`. Never merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 100 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/tied-interim.md` and push. Do not name your model.
