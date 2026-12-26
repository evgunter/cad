# Sketching by constraints and dimensions: designer A

## Recommendation

**A sketch stays a profile written in steps. What is added is that a number in a step may be *sketched*: its value is where the person drew it, and *relations* on the profile fix it.** The solver finds the sketched numbers, and the steps then replay as they do today. *(likely)*

The part of the model that is missing is not a solver. Today a clicked 23.41 mm and a typed 20 mm are the same thing, a free variable, so the document records as meant a number nobody meant (`[intent.stored]`). Once it can say "about here", relations have something to act on, and pieces, names, fillets, variables and sweeps stay as they are.

1. **Stored:** the steps, the relations, and the *drawing*: each number the profile reads, as it stood when the person last drew. No solved number is stored.
2. **Which solution:** the one reached from the drawing by moving every value in a straight line to its present one. If that path meets a place where solutions merge, evaluation refuses and says where. It never jumps.
3. **What solves:** our own small deterministic Newton inside evaluation, with an interval proof. This reverses `[open.sketch-solver]`'s leading answer, ezpz.
4. **Diagnosis:** every sketched number must be fixed, as every placement must be pinned. The GUI writes "held where drawn" on what is left, visibly. An extra relation refuses, naming the whole set that conflicts.

**What needs Ev is 1, 2, 3 and 4.** The GUI's order of work and the Python spelling are ours to pick and log.

## Corrections to the premise

- **W1–W9 is really ratified, but it predates what it should build on.** An agent wrote it (PR 79, 2026-07-23). Ev discussed it in chat, W4 was amended from that, the dragging rule is Ev's, and Ev answered "looks great!". It uses none of variables, 2-D poses or minted piece names, and assumes a sketch node with its own entities, holding opaque bytes. *(sure of the PR; I did not date each later clause)*
- **W2's mechanism would refuse ordinary edits.** It wants one box holding both the old and the new solution, with the Jacobian (the matrix of the relations' derivatives) regular throughout. The box lets every coordinate vary independently, so points that move together look as if they could collide. I tried a hole 10 mm off a slanted edge of a 100 mm bracket: one axis-aligned box fails for 100 → 101 mm. Boxes carried along the path prove 100 → 150 in one step and 100 → 300 in two. This is a 5-unknown script of mine with crude enclosures (`A/k.py`, `A/k2.py`), so it shows the mechanism and is no measurement. *(likely)*
- **DESIGN is out of date on ezpz.** It says no Rust solver diagnoses degrees of freedom. ezpz 0.2.29 documents a `FreedomAnalysis` (docs.rs, looked up today).
- **G2's "its own document, one level down" is not needed.** The profile editor already drafts a program and commits it as one edit. Relations join that draft. An agent wrote G2 in PR 32, marked "agreed".
- **P1 or P2?** "Nobody is known to need it" is true of today's users, who write code. It is no argument about people who draw, since they cannot start. Ev asked for this track, so P1 for the design. I would rank the build's document half P1 and the GUI's later slices P2, and close the two older rows into the cut.

## 1. What the document stores

- **A sketched number.** A variable is free, defined, or **sketched**, which names the one profile that fixes it. Any `Length`, `Angle` or `Scalar` a step reads can be one: a coordinate, a length, a radius, a turn. It is unnamed or named like any variable, carries no tolerance of its own, and is never a `Count` or a structural choice.
- **A relation** is an equation between measures of the profile's own points, directions, lines and arcs: distance (signed from a line), angle (directed), length, radius. Either side may be a formula over measures and variables. "Parallel" is an angle of 0 or half a turn, "equal" is `length(a) = length(b)`, "tangent" at a distance is `distance(centre, line) = radius`. These are the façade's names for one form, and the GUI recognises them for display, as it does patterns.
- **What it may read:** any piece by step id and role (§1b's reads), in either direction along the chain, since the profile is solved whole; the profile's axes; traces of a face; a profile on the same frame, as a value already fixed.
- **`hold`** is the relation "this number stays as drawn".
- **The drawing** belongs to the profile, typed and keyed by variable id. It holds the sketched numbers and the other values the profile read when it was drawn. (Without those others, sliding a sketch's anchor past a drawn point would silently mirror the result.)

**How it sits with the steps.** PATHS keeps "no step solves anything": given numbers, each step is still a closed form. Three rules stop a fact being said twice:

- **What a step can construct is constructed.** Picking "tangent" at a joint writes `.tangent()`. Two concentric arcs read one point. A relation is for what no step says.
- **What a step checks, it states.** `Start.arrives_tangent()`, a `line_to` onto a bound ray, and `Center`'s endpoint are checked today. Where their numbers are sketched, the check is one of the equations, and nobody writes it again.
- **A claim that should only be checked is an assertion**, not a relation. *Not yet:* an assertion reads no 2-D measure.

## 2. Variables, names, lanes, and which solution

- **Variables.** A dimension's value is a slot, so typing 20 mm mints a variable that can be named, shared or given by a formula. A named sketched number may be read elsewhere, and reading it depends on the profile.
- **Names do not move.** A piece is a step's id and a role. A re-solve changes neither. *(sure)* This is the strongest argument against a separate sketch node.
- **Which solution.** All read values, and the misfit of the rough drawing, go linearly from the drawing's to today's. The solution is followed and proved unique at each piece of the path, in as many pieces as it takes. So the result is a function of the document alone. It keeps W's ban on following the history of edits: 60 → 95 → 60 returns the first shape.
- **Changing a value never redraws** (W4, kept). A drag, or adding or removing a relation, replaces the drawing with what is on screen, because that is what the person accepted. "Redraw here" is the explicit act for the rest. Bulk re-witnessing has no use left.
- **Lanes.** At `f64`, solve. At an interval, `f64` proposes and containment admits (`[scalars]`' existing rule). At a dual, one linear solve gives the exact tangent. In the symbolic lane a solved number is an opaque symbol.
- **Equations linear in the sketched numbers are eliminated in closed form first**, as expressions. Most dimensions on an axis-aligned sketch are then exact, need no iteration, and stay provable to the `unproven-coincidence` lint. A coincidence resting on a nonlinear relation is reported by that lint until it learns to read relations. *(likely)*

## 3. What solves

**Build it, inside `editor-core`'s evaluation, upstream of the profile's validation.** Its answer is numbers that pass replay and `Profile::validate` unchanged.

- The residuals are readings of our own replayed pieces, so they exist once and work at every scalar. ezpz has its own entities and 25 constraint kinds. Adopting it means keeping a second statement of every measure in step with ours.
- What ezpz would save is a Newton iteration on small dense blocks. The path, the proof, the exact elimination, the set named in a refusal and bit-identity (`[determinism]`) are ours either way.
- ezpz is worth keeping as a test oracle, and as a proposer while dragging, if measurement shows ours too slow.
- **One thing the profile crate lacks:** a door that gives each piece's line or circle without judging joints or trims. A rough drawing fails those gates, and they matter only at the solution. `prefix_emission` is close, but it refuses as replay does. What a fillet draws is not readable by a relation at first.

## 4. What a person is told

| Situation | Read from | Said |
|---|---|---|
| numbers unfixed | the graph of relations and numbers alone | "3 numbers are not fixed", lit. The GUI holds them as drawn and shows them as held |
| too many relations | the same graph | "these four say one thing too many", all lit, never "the last one". Offers: remove one, assert it, or let a held number go |
| relations that repeat one another by a theorem (three angles of a triangle) | rank at the drawing | "these depend on one another here". The graph cannot see this, so it is not called over-constrained |
| no path | the path's proof | "the sketch follows until `w` = 90 mm, and 95 is asked", the relations lit. Offers other solutions if any are found, each proved. Picking one redraws |
| solved, but not an outline | replay | today's refusal, at its step |

An unfinished sketch is legal at rest and refuses at evaluation (`[recipe.doors]`). `WitnessBifurcation` is replaced by the fourth row. "Did not converge" is never said.

## 5. The GUI

**First version**, in the existing profile editor: click a rough outline (clicked numbers are sketched, typed ones are not). Pick one or two pieces and choose a relation or type a dimension. Four tones: sketched, held, fixed, in conflict. Adding a relation releases the fewest held numbers it needs, never a typed one. Drag a held point, previewed, committed on release, stopping at a wall. **Waits:** guessing relations while drawing, mirror symmetry, splitting overlapping curves into regions, trimming, showing how near a wall is.

## 6. What a person writes (spelling illustrative)

```python
slot = (start(about(12*mm, 9*mm)).line_to(about(50*mm, 11*mm))
        .tangent().arc_to(End(about(52*mm, 28*mm))).tangent().line(about(35*mm))
        .tangent().arc_to(End(Start.arrives_tangent())))
relate = [parallel(bottom, plate.bottom), antiparallel(top, bottom), distance(bottom, top) == W, ...]
```

`about(x)` marks a number as sketched. Rust has the same function. `hold_rest()` writes the holds; nothing is held unsaid.

## Worked example 1: a slot dimensioned from its edges

A 100 × 40 mm plate (`H` = 40) with the rounded slot above as an inner loop. **The person** draws it roughly and asks for: width `W` = 12, overall length `L` = 40 rim to rim, left rim 8 mm from the plate's left edge, midway in height. Today they must work out the arc centres by hand.

**Stored:** the five steps; seven sketched numbers (three points, one length); the drawing. Seven equations: the seam's own tangency check, bottom parallel to the plate, top antiparallel to it, `W`, `L`, the 8 mm gap, and `distance(bottom, plate.bottom) = distance(plate.top, top)`. Seven fix seven.

**Solved:** `W`/2 = 6 radius, sides at y = 14 and 26, arc centres at x = 14 and 42.

**Upstream edits:** `H` → 60 and `W` → 16 give sides at 22 and 38, centres at 16 and 40, straight run 24. No name changes, so an edge fillet on the slot's wall still finds it. `L` → 10 asks for a negative run: replay refuses at that `line`, and the sketch lights `L` and `W`.

## Worked example 2: two solutions

Anchors A = (0, 0) and B = (`w`, 0), and a corner P with |PA| = `a` = 50, |PB| = 40. P may stand above or below AB. **The person** draws P above at `w` = 60. **Stored:** P sketched, two relations, the drawing (P ≈ (37.5, 33.1), `w` = 60). Nothing says "above"; the drawing does.

- `w` → 85: P = (47.8, 14.7), above.
- `w` → 95: no triangle exists past 90. Refused: "follows until `w` = 90". Only what reads the profile fails.
- `w` → 60 again: P = (37.5, 33.1), above. Had a rebuild written its solution back near 90, rounding could have chosen the side.
- `w` = 95, then `a` → 60: the straight path from the drawing stays clear, so it builds, P = (58.0, 15.3), above. Doing the two edits in the other order gives the same bits.
- To want it below, the person drags P across, which stops at the line unless they push through with the modifier key. That redraws.

## Alternatives, as final states

- **A sketch node with its own points, lines and constraints, lowered to a profile.** The usual design, and best at loose lines trimmed into loops later. It loses because there would be two vocabularies for an outline, two sets of names and two fillets (`[one-way]`; the profile README's V4 rejects a table of vertices for this reason). The case for it returns if region-splitting becomes the way people draw.
- **A tool that writes steps and keeps no relations.** Simplest, no solver in the model. It loses because an upstream edit no longer follows: the document holds numbers nobody meant.
- **Closed forms only, each two-way choice stored as a side.** Exact and provable, as mates are folded. It loses because it is not total, and because the stored sides depend on the order of construction, which adding a relation changes. Its good part survives as the linear elimination.
- **Keep W1/W2 as written.** Loses on ordinary edits (above), and stores derived numbers as opaque bytes.
- **Take whatever Newton lands on.** What several CAD tools do, from memory. Flips silently (`[intrinsic.no-guess]`).
- **Build under-fixed sketches, moving free points least.** Friendlier, and defensible. It loses because the result rests on numbers nobody wrote, and an upstream edit drifts them. Writing holds costs the person nothing in the GUI. This is the closest call, and easy to loosen later.

## Ratified text this changes

- `editor-core/README.md`: W1 (drawing, typed, not a solved assignment), W2 (a path, not one box), W3 (the refusal's content), W6 (no commit-time residual). W4's rule, W5, W7 and W9 stay. W8 keeps only "no jump, and a proof"; its storage waits for the mate design. `witness.rs`, `ReWitness`, `ReWitnessBulk` and S40's two stubs go. Ev said "keep them for now" of the stubs, so say so.
- DESIGN: `[open.sketch-solver]` closes; `[variables]` gains *sketched*; `[intent.statements]` gains relations. GUI-DESIGN G2 and GQ1; ERROR-DESIGN E8's wording. PATHS §7 keeps "constraint solving" out of the algebra and points to the relations.

## What I want measured, and what it would change

1. **Size after linear elimination**, on real sketches: how many unknowns remain, and the largest coupled block. Mostly under ~10: dense blocks suffice. Above ~50: sparse algebra, and ezpz as proposer gets attractive.
2. **Pieces of path and time per proof** for edits of 1%, 50% and 3×. If common edits need hundreds of pieces, or exceed a frame or two, prove only at commit and preview unproved.
3. **How often the path refuses where a person sees one obvious answer**, above all from rough drawings. More than rare: redraw after every relation, or first solve in stages. This is the outcome that could sink rule 2.
4. **Newton alone against the path**: how often it lands elsewhere. Never, on hundreds of edits: the path's proof could be a lint.
5. **ezpz**: same bits across runs and platforms, licence as published (Zoo says MIT), failures on the same sketches.

## Confidence

Relations over the steps: likely. No solved number stored: likely. Path selection: likely in principle, unsure of its refusal rate (measurement 3). Building our own: likely. Refusing under-fixed sketches: likely, close.

## What I was missing or could not check

- **It waits on other tracks:** SELFREF's point, piece and direction reads (U1–U4), and REPEAT's new walk. The build should start after them. The cut: the document and graph layer; the carrier door; the solver and proof; Python; the GUI.
- Unchecked: that carriers can be read ungated from the walk; how a drawing records a face's trace when its direction changes; relations inside `each k` when the count changes (I assume today's count is used all along the path).
- No real sketches to hand, and no user evidence beyond Ev's request.
- The checkout is shallow, so provenance is from PRs 79 and 32, not from `git log`. How other sketchers behave is from memory; ezpz is from docs.rs and Zoo's announcement.
- The brief calls W1–W9 "text to question", but omits that Ev shaped W4 and the dragging rule. Both are kept here.
