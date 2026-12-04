# A rim near a node: what the union owes

## For Ev

**Recommendation after round 1 (likely).** The boolean's crossing reading decides more than where the
rim crosses A's wall. It also decides the run of rim between two crossings: how far off the wall that
run stands, read against the band. It refuses there, before anything is built, naming the operands and
with the pose as the lever.
- Definite keeps the run off the wall, as today.
- In band refuses: row 1 of `[failure.taxonomy]`, the user's input is ambiguous at this tolerance.
- Zero refuses: row 2, `Unbuilt`. The kernel has no way to build a rim lying along the wall over a run.

A finding the gate makes on a door's result stays a fault the gate caught.

**One fork remains, and it is yours.** Is the refusal owed per pose, or per result?
- **Per pose** (the other designer's lean): all six cells refuse.
- **Per result** (my lean, likely): only the cells whose result keeps the piece of cap that the run
  bounds refuse. Those are `∪` in both orders and `B ∖ A`. `A ∩ B` and `A ∖ B` build. Their answer is
  the same whichever way the run is decided, so they hold nothing in band.

The test row's "all six alike" holds under per pose. Under per result it is re-pinned to "alike per
operation in either operand order".

**The premise, corrected.** Both designers found the same; it is sure, measured on main with a probe in
`settle`.
- **The shape.** B's cap stands `d` off A's axis. Its rim crosses A's wall twice, `2d` apart. Between the
  two crossings the rim bulges out past the wall by `d²/2`.
  - So a union keeps a **lune**: a face of B's cap between the rim arc and a straight line (where the cap
    plane cuts A's wall), `d²/2` wide.
  - The two "tied" edges are that circle and that line. They are not two circles, and their relative
    curvature is 1.
  - So neither PR 8208's coincidence ruling nor PR 8191 bears on this row.
- **The two refusals are one width read either side of ε.** At ε = 10⁻⁹ the crossings are past the band
  from about 5 zeros, but the lune stays inside it until `d = √(2Kε) ≈ 1.4·10⁻⁴`.
  - Tier 3 reads its parting at the arm: `HigherOrder` (Zero) from 15 to 3000 zeros, `InBand` from 30 000
    to 60 000 zeros.
  - Everything builds at 80 000 zeros and beyond.
- **`HigherOrder` is mislabelled.** Its text says "the two curve alike there". They do not. Only the
  short arm makes the sagitta read Zero.
- **The tie reading over-reads the lune's width four times.** It reads `2d²` where the true width is
  `d²/2`. So at `d = 10⁻⁴` the union finishes holding a lune 5·10⁻⁹ wide, which is inside the band.
- **Why the row calls it a kernel fault.** `ResultInvalid` stands as `Aborts` whatever it holds.

**Ratified text to change (likely).** The structural-act paragraph (`[tolerance]`) says in band
"refuses with the decision's own lever, at the reading or at the result's finished-body gate".
- An agent lane wrote it (674f746ed); I did not find it in Ev's words.
- Proposed: *a door's structural act refuses at the reading that makes it, in every operation whose
  result keeps a cell the act decides; the gate's findings on a door's result are faults.*
- Under per pose, drop the "in every operation…" clause.

**Under any answer (sure):**
- `TieRefused::HigherOrder` gets a cause of its own: "the two sides stay within the band of each other
  over the shorter", with the pose as recourse.
- The 4× over-read joins the open lens row
  (`a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`). That keeps the gate honest
  for bodies that come from no door, such as an import.

**Final states:**
- **R, the run read at construction, refused per result (recommended, likely).**
  - The refusal names operand cells: B's rim and A's wall.
  - The door certifies every act it makes.
  - Answers differ by operation exactly where what the operation keeps differs.
  - Reversible: yes.
- **R, refused per pose.** The same reading, but `∩` and `A ∖ B` also refuse. Their answer is defined at
  this tolerance and gets refused anyway. That is simpler, and it is what the kernel does today for
  in-band acts, such as every cell escalating at 7 zeros.
- **G, the gate's refusal typed, per result (my round-0 answer, withdrawn).**
  - It names keys of a body no caller holds.
  - It leaves the construction's act unread.
  - It depends on the tie reading measuring the lune correctly, which today it does not.

## Round 1

**1. The criterion: per pose or per result.**
- **What settles it in DESIGN.** `[coincidence.booleans]` states the obligation per result: "Its result
  holds no in-band pair, a pair of result cells whose one census number lies in band."
- **What a refusal says.** It says "your answer is not determined at this tolerance". For `A ∩ B` and
  `A ∖ B` the answer is determined: the lune is a cell of B's material outside A, and those results drop
  it whichever way the run is read. So no refusal is owed there (likely).
- **What does not settle it.**
  - `[one-way.readings]` makes the reading one per pose, which says where the reading sits, not which
    results it may refuse.
  - The code has precedents both ways:
    - the 7-zero `VertexOnCurvedFace` escalates in every cell;
    - the row's `ByOrder` poses refuse `SectionArcTangent` in two cells of six, by what the finish keeps.
  - Neither is a stated rule. So this is a real fork, and small.
- **A correction to my round-0 report.** I cited `Coincidence(…, Moot)` as the kernel's notion of a
  decision moot for an operation. It is not one: `DeclarationRead::Moot` means that no declaration
  settles the question.

**2. B's objections to my answer (G).**
- **"Its result holds no in-band pair."** This does not tell the two answers apart: a door that refuses
  meets it either way. But the 1·√escalate body meets it under neither answer today. G meets it only
  once the tie's 4× over-read is fixed; R meets it for door results whether or not that is fixed.
  Partly met, so the point goes to R.
- **The finding names keys of a body no caller holds.** Met: not at all. A refusal's recourse has to be
  on the operands. Conceded.
- **At 1·√escalate an in-band lune passes the gate.** True. It counts against G as written. Conceded.
- **The construction stays uncertified.** True: the door keeps the run off the wall, a structural act,
  without ever reading it. `[coincidence]`'s "Zero acts …, in band refuses" governs that act. Conceded.
- **What follows.** Once every act is read at construction, a gate finding on a door's result is a
  construction that certified what it could not. So B's "a fault the gate caught" is right for doors,
  and I withdraw my change 1 (a `ResultInvalid` standing derived from its findings) for door results.

**3. Is my objection answered?** No. B's report lists "one pose, different answers by operation" as a
con of G. That asserts the per-pose criterion; it does not argue it.
- The objection can be met inside R: the reading knows which side of the run the cap's piece lies on.
  It is OUT of A.
- The door knows which cells its operation keeps: `∪` and `B ∖ A` keep B's OUT cells, `∩` and `A ∖ B`
  its IN cells.
- So the refusal can be per result and still sit at the reading, with no gate involved (likely, not
  traced to the function).

**4. Has my position moved?** Yes:
- from the gate to the construction's reading;
- from "ResultInvalid by finding" to "a fault at doors";
- toward B's `[tolerance]` change.

I still hold per result over per pose. A final state I expect both designers to accept is R, with the
`[tolerance]` change, the `HigherOrder` split and the lens row, and per pose against per result left to
Ev as the one fork.

## For the orchestrator

- **Probe (not committed).** An environment-gated print in `tied_vertex_errors`, plus a probe test of
  the one-cap pose over `k`:

  | `k` (zeros) | Result |
  |---|---|
  | 7 | every cell escalates `VertexOnCurvedFace` (9.9e-9) |
  | 15, 40, 3000 | `HigherOrder` |
  | 30 000, 45 000, 60 000 | `InBand` (1.8e-9 at 30 000) |
  | 80 000, 1e5 | everything builds |

  - `A ∩ B` and `A ∖ B` build throughout.
  - The probe printed the edges as circle and line.
- **Errors in the brief.**
  - "two circles" is wrong.
  - "parts past second order" is wrong.
  - 3000 zeros is red on main too.
- **Not measured.**
  - When the row went red; not bisected.
  - Other poses, and other ε.
  - Where R's reading sits: it is likely wherever the boolean splits the rim at the two crossings and
    classifies the middle piece.
- **Off-question defect for a row (P2).** The tie's 4× over-read lets a lune whose width is in band
  finish. Witness: the one-cap pose at `d = 10⁻⁴`.
- **Identity slip.** My first commit on this branch (`276489ab2`) has a co-author trailer naming a model.
  The no-force-push rule kept me from rewriting it. The branch is never merged, but say whether it
  should be scrubbed.
