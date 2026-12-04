# EMBEDCORNER: lune-width (implementer brief)

**Decided** (the rim-near-a-node design fork, both designers agreed, 2026-12-04; it follows `[tolerance]`'s structural-act clause, which Ev ratified on PR 5113, decision 3). A face whose two edges meet at both ends, a **lune** (or a lens), has a width: the most one edge's span stands off the other's carrier between the two shared ends. Tier 3 reads each such vertex alone today. It levers the parting at the tie's arm and reads ½·κ_rel·arm², which for a lune is 4× its true width. And it calls a Zero there `HigherOrder` ("the two curve alike"), even where the two curvatures differ by 1 and only a short edge makes the sagitta read Zero.

**Your unit:**
1. **One reading of a span's height.** It answers how far a span of one curve, between two given points on it, stands off a carrier, at the band: definite, in band, or Zero. State it over carriers and spans, not edges. A second caller, the boolean's crossing reading, may use it later, at a point where the section is not yet an edge. Do not build that caller.
2. **Tier 3 reads a lune or lens with it.** Where a tie's two edges share both ends, read the pair's width with the span-height reading, not with the per-vertex sagitta. That is the 4× fix.
3. **`HigherOrder` splits by what it reads.**
   - "The two sides stay within the band of each other over the shorter edge" gets a cause of its own. Its recourse is the pose (the operands), and its standing is Zero → not built (`[failure.taxonomy]` row 2), or in band → the operands' ill-conditioning (row 1).
   - "Curve alike" (curvatures agreeing at the vertex) keeps its own cause and recourse.
   - Name each cause for what it reads, and correct the sentence and recourse texts.

**Rows:**
- `work/embedcorner/tier-3s-tie-reads-a-lunes-width-four-times-too-wide-so-a-union-keeps-an-in-band-lune.md` (P1, yours: set `status: dispatched`, `pr`, `branch`).
- It serves `a-rim-fifteen-zeros-off-a-node-…` (P1). That row's gate half is a sibling lane's (`embedcorner/gate-standing`), and so is its re-pin.

**Branch:** `embedcorner/lune-width`, off `origin/main`.

**Coupled lane, live at the same time:** `embedcorner/gate-standing` gives `ResultInvalid` a standing per finding, so a gate finding in band refuses typed, Zero-unbuilt refuses `Unbuilt`, and only a definite finding aborts. Your new cause needs a standing there. Whichever lane lands second adds the arm. Say so in your PR, and read the other branch before you land.

**Read first:**
- Both designers' final reports, `design/rim-near-a-node.md` on `origin/embedcorner/design-rim-near-a-node-a` (d0c1764e4) and `-b` (82a5cca236). They hold the geometry, the probe table and the arithmetic.
- `crates/topo/src/tied_vertex.rs` (`settle`, `tied_vertex_errors`, the `HigherOrder` and `InBand` causes), `rest_facts.rs`'s `TiedVertex`.
- `docs/DESIGN.md` `[topology.tiers]` (the tied-vertex sentences), `[tolerance]`, `[coincidence.booleans]`, `[one-way.readings]`.
- The lens reading (`lens_reading`, `Corner::lens` in `injective.rs`, PR 8188, still open on `embedcorner/lens-second-order`). It is the embedding question's two-vertex shape; say whether the span-height reading should be shared with it, and do not change it.

**Witnesses** (`crates/sweep/tests/bisector_nodes.rs`, the one-cap pose; band at witness ε: zero 1e-9, escalate 1e-8):
- `d` = 1e-4 (1·√escalate): today every cell builds with a 5e-9 lune, which is in band. After your change, ∪ (both orders) and B ∖ A refuse at tier 3 with the new cause, in band; ∩ (both orders) and A ∖ B still build.
- 15 and 3000 zeros: the new cause, Zero. 30000 zeros: the new cause, in band. Not `HigherOrder`.
- Build these as ordinary rows in a test file of your own. Leave `a_rim_near_a_node_answers_alike_in_either_operand_order` itself to the gate-standing lane: its re-pin needs both changes.
- Near misses: a lune just past the band (`a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it` puts the honest edge at `√(2·c·Kε)`, `c > 1`), and a tie whose curvatures genuinely agree, which must keep the "curve alike" cause.

**Guards, each with a mutant at its real use site and a row it reds:**
- the lune reads at the span height, not the per-vertex sagitta;
- each split cause is chosen by what it reads.

Run the mutants singly. For any cover you disclose, build the input that reds the covered guard with the cover intact.

**Measure:** topo's and sweep's suites (the slow set included for `bisector_nodes`, `split_across_a_revolve_seam` and any test file whose name spells tie or lune), and the tour walk. List every move. A move from built to refused must hold an in-band or Zero lune: name its body and its width. Any other move is a finding. Stop and report it, and do not re-pin it.

**Discipline:**
- `docs/prompts/implementer-discipline.md`, BY PATH. Read it in full; it is binding.
- `briefs/wave2-common.md` on `origin/embedcorner/briefs`.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- A private target dir outside the worktree, and a private scratch dir. Never the session scratchpad.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com`. No other email or personal identifier goes anywhere. Do not name your model, in a trailer or anywhere else.
- **End your turn at each decision point and at your report.** Messages reach you only between turns.

**Review tier: single, FULL, on Opus** (Ev's all-Opus instruction for this sitting). It changes what tier 3 certifies. A wrong width either passes an in-band lune or refuses a valid body.

**If a genuine design question surfaces**, finish what is unambiguous and report it. Do not decide it.

**Report:** the frozen head, the PR number, the moves, the mutant table, CI, and the open items. Open the PR yourself, titled `embedcorner/lune-width: …`, its body in the record format of the other EMBEDCORNER PRs, with main's known reds.
