# EMBEDCORNER: review of lune-width (PR 8281), single FULL

**What you review:** PR 8281, `embedcorner/lune-width`, at the **frozen head named in your dispatch message**. Its base is `main`.
- The unit implements part of the rim-near-a-node design answer. Both designers' finals are `design/rim-near-a-node.md` on `origin/embedcorner/design-rim-near-a-node-a` (d0c1764e4) and `-b` (82a5cca236): one span-height reading; tier 3 reads a lune at its width, which fixes a 4× over-read; and `HigherOrder` split by what it reads.
- The implementer brief is `briefs/lune-width.md` on `origin/embedcorner/briefs`. Treat it as a hypothesis about the tree; it already had one error (the 30000-zero witness).
- The PR body states what the change makes true, the trace, the mutants, the moves and the sweep. The claims below are drawn from it.
- A coupled sibling, PR 8269 (`embedcorner/gate-standing`), gives each gate finding a standing. It is not yours to review, but claim 8 asks about the seam.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Your commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your model.
- Write the report to `review/lune-width.md` on a branch `embedcorner/review-lune-width`, push it, and send the orchestrator the commit via send_message. End your turn there. Do not poll on.

**Tier: single FULL review, on Opus 5.5** (Fable is out for this sitting, per Ev). It changes what tier 3 certifies. A wrong width either passes an in-band lune or refuses a valid body.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **`span_height` brackets the true height.** For every span/carrier pair it answers (line, circle and ellipse spans; line and circle carriers): `lower` ≤ the true greatest distance of the span off the carrier ≤ `upper`. Check the derivation of each term of `upper`:
   - `δ`, the farther end's distance;
   - the span's bulge off its chord, `K·L²/8`, with `K` and `L` from `extent::edge_arc_sup`. Is `K` an upper bound of the curvature over the whole span (an ellipse's curvature varies)? Is `L` an upper bound of the length?
   - the carrier's bulge over the chord, `h²/(R + √(R² − h²))`, and what happens when `h > R`.

   Check also that `lower` is a certified lower bound (clearances computed with what rounding?), and that a span reversed in parameter, or with `t0 > t1`, is read right. Build a probe whose true height you know in closed form, and compare.
2. **The lune guard qualifies exactly the lunes.** `tied_vertex::lune` reads a pair that shares both ends, leaves both ends the same way (`same_way`), and does not curve alike.
   - Find a pair it reads that is not a lune of one face (the face between them is not the one beside both spans).
   - Find an in-band lune that escapes it: a curve-alike skip, a `None` carrier, a pair whose shared ends are reached through different vertex keys at one point (8188's lens is two vertex keys at one point).
   - `same_way` is unpinned (M8, M9). Try to build the witness the PR says no door makes: an edge past a half turn against a chord. Look past `Profile::validate`: revolve, split, the boolean's own sections, imported or hand-built pieces in `topo`'s test builders.
3. **It only adds refusals.** A definite width goes on to the ray and the tie as before, so a pair that finished on main still finishes unless its lune is not definite. Read `settle` against main to check this, including the straight-pair exception, which now keys on `CurveAlike`.
4. **`CurveAlike` against `Narrow`.** `curve_alike` reads both sides straight, or neither curving, or `½·κ_rel/κ_max²` Zero, levered at `1/κ_max`.
   - Is that ratio decided soundly at the band (units, the lever, a small `κ_max`)?
   - Find a pair with clearly different curvatures that reads `CurveAlike`, or one that truly curves alike that reads `Narrow`.
   - What does a line beside a very large circle (`κ_max` → 0) read?
5. **The trace and the band edge.** The table puts the edge at `√(2Kε)`; ∩ in both orders and A ∖ B build throughout. Re-run at least `d` = 1e-4, 1.41e-4 and 1.42e-4, and 30000 and 50000 zeros, in all six cells, B ∩ A included.
6. **Every move is a lune.** Each built → refused row holds an in-band or Zero lune, with the width the PR states. Check the re-pin helpers `keeps_the_lune` and `narrow`: can either pass whatever the result? Check the 1e-12 refused → refused move (`MapResidual` → `Narrow(Zero)`). Is the re-pin right, or should it stand as a finding?
7. **The mutant table.** Re-run M1, M3, M4 and M5 at least, singly. A mutant at its real use site must red the named rows.
8. **The seam with gate-standing (PR 8269).** `Narrow(Zero)` is meant to stand as unbuilt (`[failure.taxonomy]` row 2) and `Narrow(InBand)` as the operands' ill-conditioning (row 1). Is the cause's data enough for that standing to be derived, with no second spelling? Is `NARROW`'s `SizedDecision` ending consistent with the other in-band endings?
9. **The sweep.** The PR lists `Margin::sagitta(` sites levered at an arm, and says `injective.rs`'s `tie.arm` readers and 8188's lens see only definite lunes now. Check that claim: can a kept tie reach `injective.rs` with a lune whose width is definite but whose per-vertex sagitta, levered at the arm, crosses the band the wrong way?
