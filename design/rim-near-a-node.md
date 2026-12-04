# A rim near a node: what the union owes, and where

## For Ev

**Recommendation (likely): the boolean's reading of a curve's crossings
of a surface decides the run between two crossings too, and refuses
there, before it builds.** The cap's rim pokes out of A's wall by
`d²/2` between two crossings `2d` apart. Nothing at construction reads
that height. The union keeps a sliver face of that width, and the gate
then refuses it as a tie. Under this answer the run is read at the
band: definite keeps the run off the wall, as today; in band refuses
with the pose as lever; Zero refuses as an unbuilt arm (the rim lying
along the wall over a run). The pose belongs to the two operands, so
all six cells answer alike. `ResultInvalid` stays what the row calls it
here: a fault caught by the gate.

**The premise, corrected (sure, measured on main with a probe in
`settle`):**
- **It is a circle and a line, not two circles.** At 15 zeros
  (`d` = 1.5e-8; band zero 1e-9, escalate 1e-8), every refused tie
  pairs B's rim circle with a line. The line is where B's cap plane
  meets A's wall (`x = ±√(1−d²)`).
- **They do part at second order.** Their relative curvature is 1. The
  parting reads Zero because the arm, the line's length `2d` = 3e-8, is
  short: its sagitta `2d²` is 4.5e-16. The tie's angle reads Zero at
  that arm for the same reason. So `HigherOrder` is the wrong cause. Its
  doc ("curve alike to second order") and its recourse ("curve apart
  along the one they share") are both false here.
- **The two refusals are one question.** The tied edges are the two
  sides of one face: the piece of B's cap outside A, a lune between the
  rim arc and the line, `d²/2` wide. At 15 zeros its width is Zero. At
  3000 zeros (also red, `HigherOrder`) it is Zero too. At 30000 zeros
  it is in band (the margin of 1.8e-9 is the tie's `2d²`). Only the
  band's verdict on one width changes.
- **The answer depends on what each cell keeps.** ∪ (both orders) and
  B ∖ A keep the lune and refuse. A ∩ B and A ∖ B keep the cap's inside
  part, whose corner at the same vertices is near π, and they build.
  So clearing the tie at the gate would still leave the row's "all six
  alike" broken.
- **The gate does not catch every case either.** At `d` = 1·√escalate
  (1e-4), all five cells I ran build. The lune is then 5e-9 wide, which
  is in band, but the tie reads `2d²` = 2e-8 and decides it. A lune
  closes again at its far end, so the per-vertex tie over-reads its
  width by 4. A result holding an in-band pair passes today.
- **PR 8191 does not bear on this.** It concerns the embedding
  question's reading, which runs after tier 3 passes. This body refuses
  at tier 3. Nor is this 8208's coincidence: the two edges are on
  different carriers.

**Is `ResultInvalid { TiedVertexUnread }` the typed refusal
`[failure.taxonomy]` asks for? Here, no (likely).** DESIGN
`[coincidence.booleans]` says a union "refuses what falls in the sliver
band. Its result holds no in-band pair". The construction certified two
transverse crossings and kept the run between them off the wall, but
never read how far off. The body it built holds a Zero-wide face. That
is something certified at construction that the census cannot confirm:
a fault, with the gate doing its job as backstop. The finding also
names `VertexKey(9v1)` of a body the caller never receives, which no
caller can act on.

**Ratified text I would change.** `[tolerance]` (the structural-act
paragraph) says in band "refuses with the decision's own lever, at the
reading or at the result's finished-body gate". `git log -S` finds it
written by an agent lane (commit 674f746ed, the embed lane), not in
your words. Read loosely, it lets a reading the construction never made
show up later as a typed gate refusal, as here. Proposed: a door's
structural act refuses at the reading that makes it; the gate's
findings on a door's result stay aborts, a fault the gate caught. The
gate's typed refusals are for bodies that did not come from a door
(import, `⊔`'s graft). Confidence: likely. If you meant the gate as a
legitimate home, answer G below follows.

**The answers, as final states.**

**R: the crossing reading owns the run (recommended, likely).**
- What is true: one pair-outcome reading (`[one-way.readings]`, "a
  curve's crossings of a surface") answers the crossings and, for each
  run between two adjacent crossings, the run's height off the surface
  at the band.
- Its three arms: definite keeps the run off the wall, as today; in band
  refuses at the reading with the pose lever; Zero refuses as an unbuilt
  arm (row 2, `Refusal::Unbuilt`), the rim lying along the wall over a
  run. Building that arm later would drop the lune: B's wall would meet
  A's wall along the rim arc at a near-flat crease.
- Consequences:
  - the six cells refuse alike at 3000, 15 and 30000 zeros and at
    1·√escalate, where today's result passes holding an in-band face;
  - the row's doc stands, and its kernel-fault verdict stands;
  - the band edge moves from where the tie decides (`2d²`) to where the
    width does (`d²/2`).
- What it leaves possible: the same over-read in tier 3's tie on an
  imported lune (below).
- Reversible: yes.

**G: the gate's refusal is the answer, typed (defensible, I lean against).**
- What changes:
  - `BooleanError::ResultInvalid`'s standing is derived from its
    findings: row 1 where every finding is row 1, an abort otherwise;
  - `HigherOrder` splits into "curve alike" and "within band over the
    whole arm";
  - the row is re-pinned per operation: three cells refuse, two build.
- Pros: small; uses the gate clause as written.
- Cons:
  - one input pose gets different answers by operation;
  - the refusal names keys of a body nobody holds;
  - the 1·√escalate body with its in-band face still passes;
  - the construction stays uncertified.

**P: pass the tie (as before 8097). Rejected (sure).** It builds a
body with a 1e-16-wide face, against `[coincidence.booleans]`.

**Separately, under any answer (likely):**
- Tier 3's tie should not call a pair `HigherOrder` when its relative
  curvature is decided non-zero and only the arm makes the sagitta read
  Zero. Proposed: a cause of its own, "the two sides stay within band
  of each other over the shorter", with the pose as recourse.
- The lune's width is a two-vertex fact that the per-vertex tie reads
  4× too large. It belongs with the open lens row
  (`a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`).

## For the orchestrator

- **Measurements** (main `b7db460e6`, dev build, witness ε; an
  eprintln probe in `tied_vertex_errors` plus a five-cell probe test,
  neither committed):
  - 15 zeros: ∪, B ∪ A and B ∖ A refuse `HigherOrder`; A ∩ B and A ∖ B
    build;
  - 3000 zeros: the same split, `HigherOrder`;
  - 30000 zeros: the same split, `InBand` (1.8e-9);
  - 1e-4 and 2e-4: all five build.
  - Not run: B ∩ A; the other poses; other ε.
- **Ties logged:** `x` is the circle (`bend` 1), `y` the line; sine
  about 1e-8; arm = extent = 2d. Edge keys vary by order.
- **Brief errors:**
  - "two circles" is wrong;
  - "parts past second order" is wrong;
  - 3000 zeros (0.03·√escalate) is red on main too, `HigherOrder`.
    NOTE-2's toggle cleared it along with 15 zeros, so the brief does
    not mention it.
- **Not done:** bisecting when the row went red. The `PRE8097` toggle
  clearing 15 zeros fits "8097 exposed it".
- **Off-question defect to file (P2, embedcorner):** tier 3's per-vertex
  tie passes a lune whose width is in band because it reads `2d²`, not
  `d²/2`. Witness: the one-cap pose at `d` = 1e-4 builds in every cell
  with a 5e-9-wide cap lune. It could join the lens row.
- **Where R's reading likely sits:** wherever the boolean splits the
  rim at its two crossings with A's wall and classifies the middle
  piece (via the bisector-plane pierce reading the test doc
  describes). I did not trace the exact function.
- The `[tolerance]` clause change is a ratified-text change, so it goes
  to Ev on an `[ev]` PR.
