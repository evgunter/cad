# EMBEDCORNER: gate-standing (implementer brief)

**Decided** (the rim-near-a-node design fork, both designers agreed, 2026-12-04). The code departs from a principle Ev ratified. `docs/DESIGN.md`'s structural-act clause (written by `[ev]` PR 5113, decision 3, b732274743) says a structural act in band "refuses with the decision's own lever …, at the reading or at the result's finished-body gate", and that a *definite* finding at that gate is a defect. PR 5113's body says the result's gate refuses an in-band pair if it survives, as the operands' ill-conditioning, never silently.

Today every boolean gate finding is wrapped in `BooleanError::ResultInvalid` (`boolean/ops.rs`, `material.rs`, `nary.rs`), and `BooleanError::refusal` gives that `Aborts` whatever it holds. Its own doc anticipates the split: "its findings mix readings in band and kernel faults. The first ladder that reads one splits it by cause." So `bisector_nodes` calls an in-band union a kernel fault.

**Your unit:**
1. **Each finding states its own standing.** A gate finding (`ValidationError`, or whatever the findings' type is) says what class it is under `[failure.taxonomy]`, from what it read: in band → row 1, the operands' ill-conditioning, with its own lever; Zero with no act built → row 2, `Refusal::Unbuilt`; definite contradiction → a fault. One source of truth. Row 0 first: ask whether the classes can be made types rather than a method.
2. **The boolean's error takes its standing from its findings.** A gate refusal whose findings are all row 1 or row 2 is a typed refusal the caller can act on. Any definite finding keeps it a fault (`Aborts`). Decide, and say in the PR, whether that is `ResultInvalid` with a derived standing or a separate variant, by DESIGN `[unrepresentable]`, not by the diff's size.
3. **The recourse names what the caller holds.** A finding names keys of the result, a body the caller never receives. Where the lineage can name the operand cells behind a finding, the typed refusal carries them. Where it cannot, say so; the designers marked this unsure.
4. **The row is re-pinned per operation.** `crates/sweep/tests/bisector_nodes.rs::a_rim_near_a_node_answers_alike_in_either_operand_order`: its doc and asserts answer alike per operation in either operand order, not alike across all six cells. ∪ (both orders) and B ∖ A refuse typed, and ∩ (both orders) and A ∖ B build at their closed forms, from the crossings' band edge to `√(2Kε)`. Its 1·√escalate cells move only once the sibling lane's 4× fix is in (below).

**Rows:**
- `work/embedcorner/a-rim-fifteen-zeros-off-a-node-ties-two-rims-at-higher-order-and-the-union-ends-result-invalid.md` (P1, yours: set `status: dispatched`, `pr`, `branch`, and clear `design`). Correct its description: the tie is a circle and a line, not two circles.

**Branch:** `embedcorner/gate-standing`, off `origin/main`.

**Coupled lane, live at the same time:** `embedcorner/lune-width` adds one span-height reading, fixes tier 3's 4× over-read of a lune's width, and splits `HigherOrder` into "within band over the shorter edge" and "curve alike". Its new cause needs a standing under your item 1. Whichever lane lands second adds the arm, and the re-pin's 1·√escalate cells land with it. Say so in your PR, and read the other branch before you land.

**Sweep:** about 30 test files match `ResultInvalid`. List every one, with its disposition: unchanged (a definite finding), re-pinned to the typed refusal (name the finding and its class), or a finding. Other programs own many of them. Check their live rows with `python3 scripts/work.py territory --base origin/main`, and name the coupled ones in the PR.

**Read first:**
- Both designers' final reports, `design/rim-near-a-node.md` on `origin/embedcorner/design-rim-near-a-node-a` (d0c1764e4) and `-b` (82a5cca236).
- PR 5113's body and Ev's comments there.
- `docs/DESIGN.md` `[failure.taxonomy]`, `[tolerance]` (the structural-act paragraph), `[coincidence.booleans]`, the finished-body gate paragraph, `[unrepresentable]`.
- `crates/topo/src/boolean/mod.rs`: `BooleanError`, `refusal`, `BooleanErrorKind`.

**Guards, each with a mutant at its real use site and a row it reds:**
- in band refuses typed;
- Zero-unbuilt refuses `Unbuilt`;
- a definite finding beside in-band ones still aborts. Build that mixed row: it is the one a naive "any in-band → typed" rule gets wrong.

**Measure:** every suite whose rows match `ResultInvalid`, the slow set for the files you edit, and the tour walk. List every move. A move from fault to typed refusal must be a finding in band or Zero-unbuilt: name it. Any other move is a finding. Stop and report it, and do not re-pin it.

**Discipline:**
- `docs/prompts/implementer-discipline.md`, BY PATH. Read it in full; it is binding.
- `briefs/wave2-common.md` on `origin/embedcorner/briefs`.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- A private target dir outside the worktree, and a private scratch dir. Never the session scratchpad.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com`. No other email or personal identifier goes anywhere. Do not name your model, in a trailer or anywhere else.
- **End your turn at each decision point and at your report.** Messages reach you only between turns.

**Review tier: dual, on Opus** (Ev's all-Opus instruction for this sitting). It changes the standing of every boolean gate refusal, which is broad and public.

**If a genuine design question surfaces**, finish what is unambiguous and report it. Do not decide it. A change to ratified text is such a question.

**Report:** the frozen head, the PR number, the sweep list, the moves, the mutant table, CI, and the open items. Open the PR yourself, titled `embedcorner/gate-standing: …`, its body in the record format of the other EMBEDCORNER PRs, with main's known reds.
