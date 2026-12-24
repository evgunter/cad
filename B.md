# A second mate that agrees with the first: designer report

## Recommendation

**Keep the refusal, and make the second step refine the one mate, not add a second.** (likely; the kernel half is sure.)

The rule: *a placement's mates state independent relations. A relation that shares an equation with a mate already written is
said by reading that mate's two poses finer, so that one mate holds both; it is never a second mate.* The person's second step
is the same gesture as the first (pick a cell on the copy and one on the target). What it writes is the same mate row with a
finer read on each side:

| step | the row reads, on each side | kind | leaves |
|---|---|---|---|
| 1 | a face | `Plane` | two slides, a spin |
| 2 | that face with an edge, or cut by a second face | `Flag` | one slide |
| 3 | and a vertex, or a third face | `Frame` | nothing |
| 1' | a cylinder or straight edge | `Axis` | slide, spin |
| 2' | that axis with a point (a rim, or where a face crosses it) | `Pivot` | spin |

The bracket: step 1 is foot on top. Step 2, picking the bracket's side and the plate's side, rewrites the row to `flag(foot cut
by side) ≡ flag(top cut by side)`. Nothing is refused, and one slide along the shared edge remains as a value.

**Why (the reason that decides it).** The brief says the second mate "agrees and adds something new". It also does a third
thing. Two plane mates are 3 + 3 = 6 equations on the copy's motion, but the poses that satisfy both form a 1-parameter family,
so only 5 are independent. The sixth is not about where the copy sits: it says the angle between the bracket's foot and side
equals the angle between the plate's top and side. That is a check on the two parts' shapes. `[placement.mates]` says "a mate
places and never checks". So "admit it because it agrees" means measuring that angle at the door, and a later edit (a draft on
the plate's wall) turns a landed placement into a refused one. A flag holds exactly the five placing equations and drops the
check: plane on plane, line on line, same side. Whether the walls then come out level is a property of the two shapes, which is
what the at-rest census reports (`[assertions]`, the flush pair). This holds for every overlapping pair, not only planes: an
equation of the motion that the rest already fix is by definition a condition on the data. (sure)

## Premise check

1. **The kernel question is already ruled, in Ev's words.** PR 5555 (2026-10-21/22). Ev: "flush by number is something that
   should be reported; the proper way to specify this would be a mate that additionally indicates that it is flush there". The
   answer given there, and approved ("that makes sense", "nice!"): a flag mate that "replaces the plane mate; it doesn't add a
   second mate. … A second plane mate at right angles still refuses, as it should". The same thread rejected a slide "that makes
   plane P ≡ plane Q" as the ordered fold of fork-log row 96. So "what should happen when a mate agrees and adds something new"
   is not open. Ev met the refusal nine days later because `Flag` is not built (`flag-and-pivot-pose-kinds` is open; no `Flag`
   in `crates/editor-core/src`), not because the rule is missing.
2. **What the finding is evidence of** is one level up: the editor models "another relation" as "another mate row", and a kind
   as something chosen per row. Under the ratified principle a kind is "the symmetry of something a cell determines, alone or
   with one cell incident to it", so the kind follows from the cells picked. The missing concept is *a mate row whose read
   grows*. The P0 `the-mate-tool-offers-two-of-the-five-mate-kinds` is the same symptom: a menu of kinds is the wrong thing to
   want.
3. **The finding's question 1 offers two fixes; the first is taken and the second was rejected twice** (row 96 on PR 4325, after
   Ev's 2026-10-03 transcript; and PR 5555). Its question 2 is answered by the table above: edge along edge after a rest is
   `Flag`; side level with side is `Flag` by a plane cut by a plane; corner on corner is `Frame`.
4. **A stale quote.** The finding cites `[placement.mates]` as saying "of a richer kind where none says it yet". Today's text
   does not have those words (`grep 'richer kind' docs/DESIGN.md` is empty).

So for Ev this is at most one question, and it is about the gesture: "the second step refines the one mate; the kind follows
from the picks". I think the orchestrator may take it without Ev, since it elaborates 5555 and is easy to change; but Ev met
this in person, so a short `[ev]` PR that shows the bracket example is defensible.

## The final state

**Kernel (`editor-core`).**
- `overconstrained` in `mate/solve.rs` is unchanged: by subgroup algebra, measuring nothing, naming every constraint.
- The finer reads are pose constructions, as `[variables.poses]` already says ("an incidence between poses is constructed, never
  checked"): a face with its edge; a plane cut by a plane; an axis with the point where a face crosses it; a flag with a vertex
  or a third plane (`corner_frame` exists). Each refuses where it has no answer (parallel planes, an axis lying in the face) as
  its construction does. All but the axis-with-crossing-point are in the open unit's "Owed" list.
- **Which pair of reads joins to which kind is a kernel fact**, beside `mate_implies`. Today it is a hand table in the viewer
  (`crates/viewer/src/one_mate.rs`, PR 9796), so the Python façade cannot say it and the table must be kept in step with the
  kinds by hand. Its home is the pose layer: given two reads on one body, the finer pose both determine, or none.
- The `Overconstrained` fault's recourse names that one mate where it exists
  (`an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate` already holds this; it should read the same
  kernel function).

**Façade and editor.**
- A mate is written by what is picked on each side; the façade spells the refinement (`seat(B.bottom, A.top, flush_along=…)` in
  5555's sketch).
- In the placement editor a pick on a body that a live row already reads extends that row where the two reads join, and opens a
  new row only where the relations are independent (today: a point and a direction, A11 (1)). A value whose freedom the
  refinement takes is said, as the viewer README's "the value rows are derived" rule already has it. The slide along the edge
  keeps its number.
- The row can be read coarser by choice (a rim as an `Axis` only): "a slot holds its own kind, and reads a finer value by a
  role".

**What it makes impossible:** a placement whose validity depends on two shapes' angles agreeing; two rows that silently mean
primary and secondary by their order; a spin frozen to a number because the only one-mate offer was a frame.

**What it leaves possible that a person may not expect:** with a drafted wall, step 2 lands (edges along each other) and the
walls are not level, and nothing says so, since the census records a flush pair only where there is one (unit row "a drafted
wall gives no flush pair"). The recourse is ratified: an assertion (`[placement.placement]`, "where two copies meet beyond what
their mates fix … its recourse is an assertion"). See open point 1.

**Reversible:** yes. No stored form beyond the two ratified kinds; the editor behaviour is one module.

## Alternatives, each as a final state

- **Admit an overlapping mate when its shared equations agree.** The door measures; `Contradictory` returns; a size edit can
  refuse a landed placement; a mate checks. Against `[placement.mates]` and A11 (1) ("measuring nothing"). Ev rejected it as the
  "fallback" (row 96). Coherent only by changing those clauses, and I see no reason to: the flag gives the person the same
  result with no check.
- **Ordered fold (datum 3-2-1): each mate fixes only what earlier ones leave.** A second plane mate would then mean exactly the
  flag built from the plane-cut-by-plane read, so it produces the same geometry. It loses as a final state because the meaning
  sits in list position: reorder two rows and the copy moves, and a row "places or declares by position" (withdrawn in row 96 on
  Ev's transcript). The flag says primary and secondary inside one pose.
- **A partial mate or pose-stated value on the remaining freedoms** (a mate equating only two planes' offsets; a slide "to where
  P meets Q"). Rejected on 5555: it is a mate restricted to leftover freedoms, and allows a half-state with the slide stated by
  poses and the spin a number.
- **Keep refusing, and offer the one mate only after the refusal** (PR 9796's shape, extended with plane + plane → flag). Same
  stored document as my recommendation. It loses on what the person sees: the most common second step passes through a refusal,
  and the join table stays in the viewer. I would keep the button as the fallback for loaded or scripted bundles, reading the
  kernel join.
- **A kind picker with all seven kinds** (the literal P0 fix). The person must know that "plane then plane" is spelled "flag"
  before picking. Fine as an override; wrong as the main path.

## Ratified text

No clause changes its decision. Two additions state what 5555 decided but DESIGN does not say in a findable place:
- `[placement.mates]`: one sentence with the rule at the top of this report and its reason (the shared equation would be a check
  on shapes). Agent-drafted, so it waits for Ev if it goes in `docs/DESIGN.md`.
- `crates/viewer/README.md`, "The placement editor commits a placement's whole bundle": "a mate row keeps what it was given" and
  "a mate that repeats an equation is refused where it is written" gain the growing row. Agent text (PR 9796 era); the
  orchestrator's to change.
- A11 (1) "two mates only where their families meet transversally, which only a ball's and a direction's do" stays true and is
  what makes "one row that grows" the general form: nearly every placement is one mate plus values. (likely; I did not enumerate
  the two new families against `transverse`.)

## Open points for the orchestrator

1. **Should the side-to-side gesture also write the assertion that the walls are level?** Lean no (unsure). The person's words
   were "level", and a drafted wall then fails silently; but a gesture that writes a mate and a claim is two statements from one
   pick, close to what Ev rejected as "constraints that fall back to being assertions". Minimum: the row's words say what it
   places ("foot on top, along the edge each shares with its side"), and the draft preview shows it. If asked of Ev, this is the
   real residual question.
2. **PR 9796's axis + plane offer should become a pivot.** It writes a frame and freezes the spin as a number because no kind
   left the spin free. 5555 names this pair (a bolt on a hole) as the pivot's case. Its table rows "plane + plane: no kind" and
   "axis + point on the axis: no kind" become flag and pivot. Belongs in `flag-and-pivot-pose-kinds`'s Owed list, or a row
   blocked on it.
3. **The unit's GUI pick says "a face, then an edge or a vertex".** The bracket case needs "a face, then a second face" (plane
   cut by plane), and the refinement of a landed row; neither is in the unit. Add both there, and close this finding against the
   unit plus the editor row.
4. **Senses.** The 2026-12-23 drive tried `opposed` and `flush` on the second mate. Under a flag there is no second sense: which side of
   the line the face lies on is part of the read, and "against a fence" versus "level with the side" is which face cuts (5555).
   I did not check how the unit's branch spells this; the editor must not offer a sense toggle that means nothing.

## What I could not check

- The `flag-and-pivot-pose-kinds` branch in progress (I read only main, `5c4bd0413`), so the reads, chart and `Flip` are as the
  unit states them.
- Ev's 2026-10-31 chat and the 2026-10-03 transcript; I rely on the finding and on row 96's account of them.
- No code was run.
