# Problem: what the door tells a person about two placed bodies that only happen to line up

**What needs deciding.** When a coincidence is not structural, its finding
carries a recourse: the edit that would make it so
(`crates/editor-core/src/coincide.rs`, `Recourse`). Ratified text (the
"recourse (Q3)" paragraph of `carriers-compare-in-canonical-form`, Ev, PR
4322) says "a residual in two placed poses recourses 'place one relative to
the other'". It was written while a solved placement was one opaque symbol per
solve. A solved placement is now an ordinary expression in the mates'
coordinates and the geometry they read, so no residual shows "two placed
poses", and the sentence names nothing the code can recognise.

Decide what, as a final state, the door should tell a person about an unproven
coincidence between two placed copies, on what evidence, and what becomes of
that sentence.

**Why it matters.** `[intent.checked]` promises the edit that would make the
coincidence one construction. For placed copies that edit is sometimes a mate,
sometimes one shared variable, sometimes nothing but an assertion, and naming
the wrong one sends the person to an edit that does not help.

**Where to look.**
- `work/coincide/a-residual-in-two-placed-poses-names-no-solve.md`, for its
  evidence: the residuals measured on `blocks_on_one_floor`
- `coincide.rs`: the module docs, `Recourse`, `Residual`, `Axes`;
  `coincide/replay.rs`: `prove_row`; `coincide/stated.rs`; and
  `crates/editor-core/src/checks.rs`, where the axis finding already names a mate
- its neighbour, a wider question on the same ground:
  `work/coincide/an-unproven-finding-names-the-variable-edit-that-would-construct-it.md`.
  Say whether the two are one question.
- PR 4322 and PR 6086 for what Ev ruled and in which words, and PR 9714 for
  the recourse built last
