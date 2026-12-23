# Designer report: what the door tells a person about two placed bodies that only line up

## Recommendation (likely)

**The door names a mate exactly where a placement can still carry the relation, decided from the placement's bundle and never from the residual. The "two placed poses" sentence is retired.**

- A **bundle** is a placement's mates plus the values (slides, spins) that set the freedoms the mates leave.
- The **residual** is the symbolic gap the replay could not show zero.
- The rule, for an unproven row with a cell read through a placement:
  1. **A mate**, where equating the row's two poses fixes a freedom that the bundle today sets by a value, and the edit door's own bundle rule admits the bundle with that mate in place of those values. The finding carries the placement, the two poses, the sense and the values it replaces.
  2. **Else a variable edit**, where the residual names one. Today that is `Recourse::OneVariable`; the neighbour row widens it.
  3. **The assertion**, offered beside either wherever one can say the row, as today.
- The order follows the door's own rungs. A mate is rung one's statement and a variable identity is rung two's.

Why this is right:

- Whether a mate helps is a fact about the bundle, not about the gap's symbols. The edit door already decides it by subgroup algebra without measuring (`mate::solve::admits`, `overconstrained`).
- Rung one proves a row whose two poses a mate equates "wherever the placement evaluates" (`[coincidence.structural]`). So a mate the edit door admits is certain to make the row structural. No residual-based recourse can promise that.
- `[placement]` already states this criterion: "a relation the placement can still carry is a mate, of a richer kind where none says it yet, and one the mates already fix is claimed, never mated twice". The recourse was never built from it.
- Ev's own words point the same way:
  - PR 5555: "flush by number is something that should be reported; the proper way to specify this would be a mate that additionally indicates that it is flush there".
  - PR 6086, for the case with no freedom left: "the intended way to deal with this situation would be to define the distance … using the same variable".
  - PR 6086, the fallback: "it would be fine to allow assertions everywhere for simplicity".
  - These are the three arms, in this order.

## Premise check

1. **The sentence is not ratified in Ev's words.**
   - It reads "A residual in two pose atoms recourses 'place one relative to the other'. Until H that names the two placements" and lives only in `docs/INTENT-STAGE4-SPEC.md` §4, which is agent text.
   - "Two placed poses" is a later paraphrase in tracker rows.
   - PR 4322's body never mentions a recourse. Its diff adds only "until stage 3 a solved pose is one opaque symbol per solve" to a tracker row.
   - Ev's whole reply there was "sounds great! does this relate to the k-lint at all, by the way?", about the two forks in the body.
   - Nothing in `docs/DESIGN.md` or a crate README carries the sentence. Retiring it changes no decision Ev made.
2. **"Two placed copies" is the wrong unit.**
   - The unit is a row with a cell read through a placement whose bundle can carry the relation. The other cell may be in another copy or built in the target space.
   - `Axes.copies` already allows `None` for a cell built in place.
3. **The residual is the wrong evidence for this arm, and is often absent.**
   - In `replay::prove_row`, a row decided at rest returns through `numeric(why)` and never reaches `one_variable`. The census is not re-run, so there is no deciding margin.
   - Under an assembly (`⊔`), rows between copies are mostly at-rest rows. A residual-keyed mate recourse is silent where placed copies mostly meet.
4. **The part of the code this points at is `Recourse` itself.**
   - `[intent.checked]` promises "the edit that would make it one construction". `Recourse` has no arm for a statement edit, which is rung one's kind.
   - The one statement edit that exists, the axis mate, lives outside it. `Residual.axes` holds the data and `checks.rs::axes_words` renders "Edit, for the axis: mate X's axis onto Y".
   - The same finding then ends with "Recourse: build the cells as one construction of the same variables". It names two edits by two mechanisms.
   - `Recourse::Assert` and `Recourse::Budget` are reasons the door could not read, not edits. `Unreplayed` already carries those reasons.
   - `[one-way.places]` says a failure "carries as data … the edit where its layer can name one, and its words are rendered from that".

## The recommended final state

- **`Recourse` is the edit, as data, of the kind the document uses for that relation** (`[intent.statements]`: location is a placement, dependency is reading a variable, else a claim).
- **Its arms:**
  - a mate (placement, source pose, target pose, kind, sense, values replaced);
  - a variable edit;
  - `ReadTheAxis`;
  - "no edit found", which is today's generic sentence.
- **The assertion stays orthogonal**, as `quieting` already is.
- **The axis edit moves into the mate arm and gains the admission test.**
  - Today it fires when one cell's axis is reached by a mate and the other copy's is not.
  - It does not ask whether that copy's bundle admits an axis mate (likely, from reading `axes_words`; not run).
  - A fully pinned collar would be sent to an edit that refuses as overconstrained.
- **Which copy is placed:**
  - only a placement whose candidate target does not read it (`[placement.mates]`);
  - where both qualify, the later-declared one, as `OneVariable` prefers the first-declared as `to`.
  - This is today's means and easy to change.
- **Richer kinds follow from the same test.** Where the relation and an existing mate fold into one kind, the candidate replaces that mate. Plane seat plus flush becomes a flag mate; axis plus seat becomes a pivot mate.
- **`Flag` and `Pivot` are ratified but not built** (`work/msolve/flag-and-pivot-pose-kinds`, open). Until then the edit door admits no such candidate and the arm stays silent. Nothing changes in the rule when they land.

Worked example, `blocks_on_one_floor`: two cubes, each rested on the floor by a plane mate, two slides and a spin, then unioned.

| Row | Bundle test | What the door says |
|---|---|---|
| Bases | n/a | Proven by rung one through the two rests; no finding |
| Tops, residual `\|h₀ − h₁\|` | A top-on-top mate fixes only what the rest already fixes, so it is refused | `OneVariable`, as today, and correctly |
| Side pairs and the abutting pair | The relation fixes the spin and one slide, both set by values, so the placement can carry it | Final state: "replace the second cube's rest, that slide and the spin with a flag mate of its base and edge onto the floor's top cut by the first cube's wall". Today: the generic sentence, since `Flag` is unbuilt |

A part placed by typed coordinates alone that touches a neighbour gets a plane or axis mate today.

**What it leaves possible:**

- Dropping values for a mate can leave another row unproven that those values held up. The door names an edit per row, not a plan for the document.
- A finding names the first arm that applies. Listing every applicable edit is a rendering choice and easy to change.

**Reversibility:** high. It moves findings' words and data, never a body or a proof.

## Alternatives and why each lost

- **A. Read the residual's symbols** (bundle values of two placements and nothing else means "mate them").
  - On the measured evidence it never fires: the side residuals also hold the floor's and cubes' profile coordinates.
  - It is blind to at-rest rows.
  - Which numbers a gap depends on does not say which freedom is free.
  - It needs a symbol-to-coordinate map that nothing else wants.
- **B. Read the cells' maps** (two cells through two `Map::World` means "mate them").
  - It names a mate for the tops, where every mate is refused as overconstrained and the right edit is the shared height.
  - Repairing it means adding the bundle test. After that the maps only locate the placement, which is the recommendation.
- **C. Retire the sentence and build nothing.**
  - Coherent.
  - Two separately placed parts that line up are told to "build the cells as one construction of the same variables", when the document's way to relate two parts is a mate (Ev, PR 5555).
  - The axis edit stays a special case outside `Recourse`, unchecked for admission.
- **D. Variable first, mate second.**
  - Ev's "same variable" answered a case framed as having no freedom left.
  - A slide written as a formula of another copy's slide and a width restates a physical relation as arithmetic through a chart.
  - Whether rung two then closes through the least-turn's `sqrt` and `atan2` atoms is unknown.

## Ratified text I would change

- **`INTENT-STAGE4-SPEC.md` §4, "Recourse (Q3)":** drop the pose-atoms line. It is superseded and never built. Its "Anything else names the residual and the assertion" line stays true.
- **`[placement]`, "Constraints are on equal footing":** "its recourse is an assertion … one the mates already fix is claimed" predates PR 6086.
  - It should read that such a relation is constructed by a shared variable where one says it, or claimed.
  - This is a re-wording to match PR 6086, not a new decision.
  - I did not check that sentence's own provenance. PR 6086's orchestrator attributes it to Ev, 2026-10-03.
- **`[intent.checked]`:** one added sentence stating the rule. The finding names the statement of the kind the document uses for that relation: a mate where a placement can still carry it, a variable where the residual names one, and the claim beside either.

## Is it one question with the neighbour?

One concept, two searches.

- **The shared concept** is that `Recourse` holds the edit as data, in rung order. Decide it once, here.
- **This row** settles the statement arm, whose evidence is the bundle.
- **The neighbour row** (`an-unproven-finding-names-the-variable-edit-that-would-construct-it`) settles how to search the residual for the variable arm. That stays its own design and is not Ev's to rule on now.
- **They touch at one point.** A placed copy's residual contains its slides and spins as ordinary variables. The neighbour's search must run after the mate arm, or it will offer "define this slide as a formula" where a mate is the statement.

I would put one question to Ev: the rule in the `[intent.checked]` sentence above. Everything else follows as today's means.

## Confidence

- The recommendation: likely.
- The sentence is not Ev-ratified text: sure. I read PR 4322's body, diff and comments.
- At-rest rows never reach the variable reader: sure, from `prove_row`.
- The edit door's bundle rule can be asked of a candidate bundle without measuring: likely. `admits` takes a doc, placement and bundle; I did not build or run it.
- A flag mate proves the wall rows through each part's construction: likely. `[coincidence.structural]` states it; the rung-one composition is owed with the `Flag` unit.
- The axis edit lacks an admission test: likely, read not run.

## For the orchestrator

- **Brief error:** the brief and tracker row call the sentence ratified via PR 4322. See premise 1.
- **Not checked:**
  - whether a slide formula would prove the side rows at rung two;
  - the provenance of the `[placement]` sentence.
- **Defects off the question, not filed** (I commit nothing):
  - the axis finding names two edits by two mechanisms;
  - the axis edit is not checked against the bundle rule.
  - Both belong on COINCIDE, or fold into this row's build.
- **Housekeeping:**
  - No build was run.
  - The worktree is removed.
  - `/root/.local/share/cad-work/coincide-dp-2` holds only the fetched PR texts (`pr4322*`, `pr5555*`, `pr6086*`, `pr9714*`).
  - While listing worktrees I saw the path of another lane's checkout and did not open it.
- **Memory:** nothing from memory was used. Nothing new is worth saving beyond this report.

