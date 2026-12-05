# EMBEDCORNER: review of gate-standing (PR 8269), dual FULL

**What you review:** PR 8269, `embedcorner/gate-standing`, at the **frozen head named in your dispatch message**. Its base is `main`.
- The unit implements the gate half of the rim-near-a-node design answer. Both designers' finals are `design/rim-near-a-node.md` on `origin/embedcorner/design-rim-near-a-node-a` (d0c1764e4) and `-b` (82a5cca236). Each finding at the result's finished-body gate states its standing:
  - in band → `[failure.taxonomy]` row 1, a typed refusal;
  - Zero with no act built → row 2, unbuilt;
  - definite → `Aborts`.
  `BooleanError::ResultInvalid` takes its standing from its findings.
- The governing text is `docs/DESIGN.md` `[tolerance]`'s structural-act clause ("in band refuses with the decision's own lever …, at the reading or at the result's finished-body gate"; Ev ratified it in PR 5113, decision 3), together with `[failure.taxonomy]` and `[unrepresentable]`.
- The implementer brief is `briefs/gate-standing.md` on `origin/embedcorner/briefs`. Treat it as a hypothesis about the tree; briefs on this slate have carried errors before.
- The PR body states what the change makes true, the table of standings, the re-classes, the mutants, the measurement and the sweep. The claims below are drawn from it.
- Its sibling, PR 8281 (`embedcorner/lune-width`), is merged. It split `TieRefused::HigherOrder` into `CurveAlike` and `Narrow(TieGap::{Zero, InBand})`. This unit's head carries the arms for those causes.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Your commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your model.
- Another reviewer reviews the same head at the same time. Do not look for, read or cite any other review of this PR until yours is pushed.
- Write the report to `review/gate-standing.md` on the branch named in your dispatch message, push it, and send the orchestrator the commit via send_message. End your turn there. Do not poll on.
- Report shape: a verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR, MINOR or NOTE, each marked DEMONSTRATED (a red probe, a mutant gone red, a compile-fail pin, a measured wrong value) or BY-INSPECTION; and the style findings the style lane asks for.

**Tier: dual FULL review.** It decides, for every finding the gate can return, whether the kernel calls it a fault or the caller's ill-conditioning. That is a broad architectural decision that every program adding a finding inherits. A wrong class either offers the caller a recourse that cannot work, or calls the caller's input a kernel fault.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **A finding's standing never contradicts its own ending.** `ValidationError::refusal` is exhaustive and has no catch-all. No finding stands typed while its rendered sentence ends in the defect ending, and none aborts while its sentence offers a move.
   - Check `a_finding_that_ends_as_a_defect_aborts`: does it read every variant through `validation_error_samples()`, or only those that have a sample?
   - Name each variant or payload arm with no sample. The PR names `ContainError::Uncrossable`; find the rest.
   - For each unsampled arm, say whether its standing and its ending agree.
2. **Every typed standing is truly in band or truly unbuilt.**
   - Find a finding the method stands `Margin` or `InBand` that can carry a definite verdict: a margin that was read and is past the band, a sign known Negative, an `Indeterminate` that wraps a structural fault.
   - Find a finding stood `Limit` that is a defect: a lane that did run and found something wrong.
   - Look hardest at these: the `incidence_read() == Undecided(c)` route for the planar, certificate and pcurve findings; `CensusEscalated` split by `is_span_precision`; `MixedDihedral` first order; `NoDihedralArm{Refused::Zero}`; `SeamRegionCoverUnresolved`; the `ShellRoleUndecided` arms; and `CensusUnsupported{ContactLane, CurvedEdge, Meeting}`.
3. **The tie's causes stand as the design says.**
   - `Narrow(InBand(c))` → `Margin(c)`; `Narrow(Zero)` → row 2; `CurveAlike` → row 2.
   - Is a tie reading Zero at a finished body truly "no act built", so that row 2 (unbuilt) is right and not `Aborts`? Argue it from the design finals and the 5113 clause, not from the PR's table.
   - Does `CurveAlike` belong on row 2 or on another row? The one-curve overlap reading is a separate path; say whether a `CurveAlike` tie that reaches the gate means a lane not built, or a construction that certified what it should not have.
   - Is the cause's data enough for the standing to be derived, with no second spelling of the same fact anywhere?
4. **The mixed-findings rule.** One definite finding aborts the list. Otherwise row 2 (and limit) ranks before row 1, as `geom_core::ladder::Evidence` ranks them.
   - Is that ranking right for the recourse? Can the offered recourse clear every finding in the list, or does it name one finding's move and leave another standing?
   - Check the empty list and a list of one finding.
   - Check that the order of findings in the list cannot change the answer: run `a_definite_finding_beside_in_band_ones_aborts` and add any order it misses.
5. **One variant with a derived standing, not two variants.** The PR argues from `[unrepresentable]` and `[failure.taxonomy]` row 2's "a standing reads a payload field only where that field is the cause". Does that argument hold? Read every `kind()`, `tag`, pncad-py and editor-core reader of `ResultInvalid`. Does any of them now need to tell a typed `ResultInvalid` from a fault, and cannot without calling `refusal()`?
6. **No caller's behaviour moved silently.** `ToolFuseRefusal::Step(error)` in the n-ary fold now delegates to the boolean's standing typed.
   - Does the fold, or anything else that reads a `Refusal`, now retry, continue, rank or report differently on a gate refusal than it did on main?
   - Find every reader of `BooleanError::refusal` and `Refusal` that can meet a gate refusal outside a test. The PR's sweep has a stated blind spot: a row that reads the standing without naming the variant. Close it: grep for `.refusal()`, `Refusal::`, `Aborts` and the Python surface.
7. **The measurement.** The PR says 24 gate refusals moved fault → typed, across 5 tests, every one in band or Zero-unbuilt, and none in topo.
   - Re-run at least `bisector_nodes` (every row), `a_touch_on_a_glued_tangent_line_reads_the_glues_decision`, and topo's `standing_tests`.
   - Is the measure probe's logging complete? Does it see every gate site (`ops`, `material`, `nary`)?
   - Are the PR's five "red on main" rows truly red on main for the same reason, and not moved by this unit?
8. **The rim row's re-pin.** `crates/sweep/tests/bisector_nodes.rs::a_rim_near_a_node_answers_alike_in_either_operand_order` now pins each operation: ∪ (both orders) and B ∖ A refuse typed; ∩ (both orders) and A ∖ B build at their closed forms; none is a kernel fault.
   - Re-run it at the band edge `√(2Kε)` (≈ 1.414e-4 at the witness ε) and either side of it, and at 15, 30000 and 50000 zeros, in all six cells.
   - Can the re-pin's helpers pass whatever the result?
   - Does the count assertion prove the pinned offsets were read?
   - Does `an_edge_near_a_node_crosses_through_the_bisector_planes` still assert something true, or does it now pin a red the design answered?
9. **The "left `Aborts` though not definite" list.** The PR leaves some mixed payloads at `Aborts` as conservative. For each, say whether a caller's in-band input can reach it at a boolean's gate. If one can, the kernel calls ill-conditioned input a fault, which is the bug this unit exists to fix. A finding without a witness is a NOTE.
10. **The seam for future variants.** Every new `ValidationError` variant now has to state a standing before it compiles.
    - Is `ValidationError::refusal`'s doc enough for a stranger adding a variant to choose rightly?
    - Is the row-2 spelling (`Refusal::Limit` until `Refusal::Unbuilt` lands, `work/onecopy/row-2-is-a-typed-standing-in-code.md`) said once and findable?
