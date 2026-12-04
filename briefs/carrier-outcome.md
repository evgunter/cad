# EMBEDCORNER: carrier-outcome (implementer brief)

**Ruled** (Ev, PR 8191, 2026-12-04): read a tied vertex at second order through one face's carrier,
and retire `tied_parted`. Ev: "nice to be able to unify and remove tied_parted as another
implementation of a similar thing".

**Branch:** `embedcorner/closed-curve-vertex-alone` (PR 8191). It is the unit row's own branch.
- Merge `origin/main` in first. 8190 (zero-through) has landed: `tied_side` now reads Through
  sides as two arms.
- The base is main once 8188 lands; until then this PR still carries 8188.
- Bring every base in by merging, never by rebasing.

**Discipline:**
- `docs/prompts/implementer-discipline.md`, BY PATH. Read it in full; it is binding.
- `briefs/wave2-common.md` on `origin/embedcorner/briefs`.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or
  tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.

**Review tier: dual (two Opus).** A new certificate. A wrong one certifies a self-intersection.

**Read first:**
- PR 8191's body. Both designers' `For Ev` sections are verbatim there.
- Their `For the orchestrator (final)` sections in `design/closed-curve-crease.md`, on
  `origin/embedcorner/design-closed-curve-crease-a` (`9ccada3b`) and `-b` (`13212650`).
- The spike's five pitfalls: `briefs/second-order-arm.md`.
- The 2026-12-04 class entries in `work/embedcorner/log.md`. Three matter most here:
  - a sufficient case coded as a definition;
  - a relaxed refusal guarding a downstream door;
  - false cover disclosures.

## Phase 1, this PR: the outcome

**The outcome is a third outcome of `sign_on`'s `Zero::Point` arm, in the carrier arm only.** Its
doc already defers "a side tangent to the separator" to the second-order arm. It holds when:
- one side of the corner departs ψ strictly at first order over the rectangle (`departs`);
- the other side is an edge of a tier-3 tie whose partner edge lies on the separating face. Find
  the tie as `tied_apart` does, from the fact, never from the cell;
- that side's `curving`, over the piece leaving the vertex, passes `curves_off` at `tie.arm`,
  with the SAME sign as the first side;
- otherwise the arm returns `None`, as today.

**The argument:** Taylor's theorem on ψ∘Φ. The first-order rate is taken across the free side,
and half the second-order rate along the tied side, levered at the tie's arm. State it at the
outcome.

**Code shape:**
- One `curving`/`curves_off` helper serves both the edge half (`second_order_edge`) and this
  outcome. Factor it out; do not copy it.
- `curving` reads only `Side`/`Curve` today. Factor that reading out so a corner's side can be read.

**Pitfalls** (binding):
1. The lever is the tie's arm.
2. The enclosure is over the piece leaving the vertex, never the hull.
3. An unbounded enclosure splits; it does not refuse. The trace shows `(−∞, ∞)` at wide cells.
4. The in-band refusal comes from tier 3.
5. The direction is the carrier's normal; never pick one from the edges.

**Through sides.** 8190 reads a side passing through the vertex as two arms. Say whether the outcome
must read a Through side against a carrier, as two arms each read like a point corner's tied side.
Phase 2 needs that answer. If it is needed, build it here with the same per-arm discipline as 8190.

**Witnesses:**
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`;
- `…_at_its_seam_…`.
Every vertex ask at 6v3 and 2v1 must move to `Embedded`. A's caveat: the carrier arm's end-to-end
verdict on these rows was never measured, only its readings. Measure it first.

**Near misses, each a red row** (none has run on either reading yet):
- the wall's edge bent toward the cap: a crossing; it must refuse;
- the cap's edge bent into the bore against a rising wall: a crossing; it must refuse;
- curvatures one band apart, both ways: read iff the true sign holds past the band;
- each mirrored, reversed, with A and B swapped.

**Guards to pin, each with a mutant and a red row:**
- the sign agreement between the two sides;
- the strict comparison against K·ε;
- the tie's arm, not the cell's;
- the leaving piece, not the hull;
- split, not refuse, on an unbounded enclosure;
- the tie found from the fact;
- the partner edge on the separating face.

Apply each mutant where its guard is used. Run them singly and in pairs. For any cover or
"completeness only" you disclose, build the input that reds the covered guard with the cover
intact. Three such disclosures were false this sitting.

**Measure** on `embedcorner/closed-curve-vertex-alone-measure`, with the census door's 90-test set
and the tour walk, before and after. List every move. Nothing may move from `Crosses`.
- **The 4 same-side ties** in `wedge_end_doors::a_nested_aligned_touch_answers_every_op`: name
  the body each is on. A new certificate on the `Crosses` body is a soundness red.
- **The census's three slowest tests** take about 15 minutes each in dev (log, 15:30Z). Run
  them, but you may run them once per side and reuse.

**8195's P1.** `a-curve-read-through-a-vertex-shared-alone-is-not-read-at-its-tie` (on
`embedcorner/two-shared-arcs`) is this outcome's pair once two shared arcs are read.
- On the measure branch only, merge 8195's frozen head `6d359244`.
- Say whether its depth walks end, and on what verdict.
- 8195 is under review: do not stack this PR on it.

## Phase 2: the retirement (a follow-up PR, stacked on this one)

File it as a P1 row at the end of phase 1. Then do it once phase 1 is under review.
1. With `tied_parted` disabled by a TMP mutant, run the census. Every pair `tied_parted`
   certifies on main today must still be certified by the carrier outcome: the 42 measured
   before 8190, plus 8190's Through moves (the boss-over-a-hole witness, 56 asks).
2. For any pair the carrier outcome fails, keep `tied_parted` for exactly those cases and file why.
   That is within the ruling, by the designers' stated rule.
3. Otherwise delete `tied_parted`, `tied_side` and `tied_apart`. Narrow `Tie` to what the outcome
   reads (likely `edges` and `arm`; keep `ray` and `parting_dir` only if a check reads them).
   Retire their rows, or re-point them to the outcome.

## Filed apart

The join presentation is a P2 row: `through_of`, `corner_of` and `sharing` for a closed edge
through the shared vertex.
- Start from `84b7973b` on the measure branch.
- Witness: the cap edge bending into the bore more tightly than the rim.
- File it in phase 1.

**If a genuine design question surfaces**, finish what is unambiguous and report it. Do not decide
it.

**Report** at the end of phase 1: the frozen head, the moves, the mutant table, CI, and the open
items.
