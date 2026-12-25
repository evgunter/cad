# Fork 2: which sheet of its surface does a face lie on?

## Recommendation

**The kernel's cone should be one nappe, not two. `Surface::Cone` becomes the half-cone running from its apex along its axis. A face then says which nappe it lies on by naming its surface, as it already does on a spindle torus.** (`likely` overall; what each part rests on is marked below.)

- **Nappe**: one of the two halves a double cone falls into when its apex is removed.
- **Why**: every cone face lies on exactly one nappe, and whoever makes the surface already knows which. Revolve decides it and then throws it away. The roughly 24 readers in the census are all recovering a fact the surface could have said.
- **What goes**: the question itself, for faces, edges and points alike. `geom_brep::Nappe`, the private `pcurve_cache::Nappe`, the `Option<Nappe>` parameters and `offset_nappe.rs` retire.
- **What stays**: real questions about the apex, such as "is this vertex the apex?" and "does this window clear it?".

**The rule to ratify**, as a sentence in DESIGN `[surfaces]` after "A kind is a locus with one chart shape": *A kind's locus stays in one piece when its singular points are taken out, so a face's surface alone says which sheet the face lies on.*
- Today's means: a cone is one nappe, its axis running from the apex into it. A spindle sheet is the lemon or the apple.
- The double cone is the only analytic kind that breaks this rule.

## Premise check

1. **The brief asks who should know a face's nappe. The flaw is one level down: the surface is wider than any face can be.** Two rules in `crates/topo/README.md` (tier 3) give this:
   - "A pole or an apex in a face is a vertex of it", so the apex is never interior to a face.
   - "A face is one region". I read that as a connected interior (`likely`).
   - A connected set on a double cone that avoids the apex lies on one nappe (`sure`).
   - The code agrees. `mesh/trimmed.rs`'s test says "no door builds one" of a two-nappe face, and that a union of two cones apex to apex keeps one face per nappe. The two-nappe faces I found are hand-built fixtures (`apex_crossing_bowtie`, `an_apex_face_on_both_nappes_does_not_lift`).
2. **The maker knows, with no height near an apex to decide** (`sure`). `sweep::revolve::axis` decides the signs of both `dr` and `dz` before its cone arm, then stores `atan(|dr|/|dz|)`. Its module doc calls the axis sign "pure chart convention". So a face wholly within the band of its apex still has a known nappe, which no reading of its corners can recover.
3. **The spindle torus is the same matter, and Ev has already settled it** (PR 6464: "1. H1 works 2. sure 3. sounds good!"). `Surface::Spindle` is one sheet, with a signed major radius.
   - **The census's section 3B is wrong on this point** (`sure`). A point on the other sheet does not read as on. With `R` signed, the form `√((ρ−R)²+h²) − r` is zero on the stored sheet only. I computed four apple points against the matching lemon, and they read 1.4 to 3.0 off, at `r ≈ 1.8`.
   - What is true: past an apex that form under-reads the distance. At 0.1 above the lemon's apex it reads 0.057.
4. **The tree half-believes this already.** `step-import::one_record` says two cones with opposite axes are "two nappes, never one locus". `step-import::recognize` turns its axis so the patch is on the opening nappe. `geom`'s own doc says "kernel faces will bound a single nappe".

## Ratified text to change

- **DESIGN `[surfaces]`**: add the sentence above, and say in the kinds list what a cone is. The existing sentence does not forbid a double cone, because its chart and residual do agree on both nappes. PR 6464's designers noted exactly that. So this is a new clause and needs Ev.
- **`crates/geom-brep/README.md`, O1**: drop the half-sentence that sends "which way 'outward' turns the distance on a cone's other nappe" to `offset_nappe::face_nappe`. The recent rewrite commits are what `-S` finds. I did not trace whether Ev ever ruled on it.
- **`geom::Surface::Cone`'s doc** ("the complete locus") is agent text.

## The design as a final state

**The surface.** `S(u,v) = apex + axis·(v cos α) + radial(u)·(v sin α)` for `v ≥ 0`, singular at `v = 0`.
- The chart normal is `radial(u) cos α − axis sin α` everywhere, always away from the axis. The `copysign` goes from the gradient and the foot.
- An offset along the outward normal always slides the apex by `−d/sin α`. `Nappe::turn` goes.
- The opposite nappe is another surface, with the axis reversed.

**Who decides, once:**

| Maker | How it knows |
|---|---|
| Revolve | the signs of `dr` and `dz`, already decided; it reverses the axis on a narrowing wall |
| Chamfer, offset, rigid move, mirror | carried from the input |
| STEP import | the side of the apex its faces' edges stand on, decided once at the file's band and refused typed if undecided |

- The seam direction `u_ref` is unchanged. A narrowing wall's seam then lies at `u = 0`, where today it is at `u = π`. The face's `sense` bit does not change, since both normals point away from the axis.
- A STEP cone shared by faces on both sides of its apex becomes two surface records.

**How each reader gets its answer:**

| Reader | Today | Then |
|---|---|---|
| Face (F1–F3, F5–F7) | corners, slants, walks, mesh points | nothing to ask |
| Edge (E1, E2, E5–E7) | its middle, origin or far end | it is on the face's surface or it is not |
| Point (P1–P5, P7) | sign of its height | its distance to the half-cone |
| Clearance of the apex (F4, E3, E4, E8, P6) | mixed in with the nappe | stays, as a question about the apex |
| Directions at the apex (D1, D2) | nappe axis × sector arm | the tangent cone is the half-cone itself |

**Near the apex, distance has to mean distance.** With `ρ` the distance from the axis and `h` the height:
- `e = ρ cos α − h sin α` is the offset from the generator's line.
- `s = h cos α + ρ sin α` is the position along the generator.
- The distance to the half-cone is `√(e² + min(s,0)²)`. I checked it on 100,000 random points, to 4e-16. It is continuous, needs no sign decided, and is `|p − apex|` behind the apex.

**This is a condition of the design.** `e` alone vanishes on the right set but is not the distance behind the apex. On a needle of `α = 0.5°`, a point 100ε behind the apex has `e = 0.87ε`, which would read as on. Today a later nappe check on the height catches such a point. Deleting those checks without this distance would open a hole.

**Undecided answers.** There is no "undecided nappe" left to escalate, fold, skip or widen, so the four treatments of it disappear. What can be in band is a length: a point's distance to the surface or to the apex. `[verdicts]` already covers that. The chart inverse still answers `singular` at the apex, but folds nothing.

**Worked example (the normal row).** `α = 88°`, and a point 0.5ε behind the apex plane at `ρ = 14.3ε`.
- Its distance to the face's nappe is 0.999ε, so it is on the face.
- Today the gradient takes the raw sign of the height and returns a normal 176° from the face's.
- Under the proposal there is one normal field, and the answer is the face's normal.

**What it does to the four filed defects:**
- *Limb 2 certifies an edge on the other nappe*: closed. The edge is off its surface by its distance.
- *The cone normal from the raw sign*: closed, as above.
- *The offset lane seeds the mirror nappe*: closed at the source. On the row's witness, the moved cone (apex at `y ≈ 1.082`) meets the 0.3 cylinder in one circle, at `y ≈ 1.382`. The circle at 0.782 that `nearest` picks today is not on the surface.
- *A far point reads inside a face within the band of its apex*: closed (`likely`). The edges project to the face's own nappe, so the leg's side is read there. I did not run it.

**Sections get simpler** (`likely`). A plane cuts a half-cone in at most one hyperbola branch, a coaxial cylinder in one circle, and a plane through the apex in up to two rays. Section components on a nappe no face holds are no longer listed only to be cleared later. A march's certificate against a cone need no longer be turned away by the edge door (`LocusCertificate::reads_both_nappes`).

**What it leaves possible.** A solver may still square its equation and find both nappes' roots. It must drop the far ones inside the one reading, as the torus solver does for its circle. A maker can still state the wrong axis. The body's vertices are then off the surface, and tier 3 refuses it.

**Reversible?** Yes: nothing persisted depends on it.

## The alternatives, and why each lost

1. **Store the nappe on `Face`.** One source of truth and no re-derivation. But readers that hold a surface and no face (the implicit form, section values, limb 2, the chart inverse) still see both nappes and need the bit passed in. Forgetting it compiles. The bit also means nothing on every other kind, and can disagree with the loops. This is the best answer if the double cone must stay.
2. **One derived face reading, passed down (`face_nappe_reading` for everyone).** It has the same hand-threading. It also cannot answer for a face within the band of its apex, so its readers still need an undecided policy, and the present four are what that produced.
3. **A nappe field inside `Surface::Cone`.** It has the right locus, but writes it two ways (flip the field, or flip the axis), and every formula carries a turn.
4. **A signed slope** (`k = tan α`, negative for a narrowing wall, `kv ≥ 0`), like the spindle's signed radius. This is the close runner-up.
   - *For*: the formulas stay free of sign tests, the normal still points outward, and revolve keeps its authored axis on every wall.
   - *Against*: which half of the `v` line is the surface depends on a number's sign, and comparing two cones must combine that sign with the axes'. The spindle needs its sign because a lemon and an apple are different shapes. Two nappes are one shape turned over, which the axis already says.
   - I lean to the axis (`likely`). It is the same principle either way, and easy to change later, so I would log the choice rather than ask Ev.
5. **Leave it, and pin the readers against each other with tests.** This was the row's fallback. It keeps 24 sites and only detects disagreement.

## What this implies for the next question (a point's distance to a carrier)

- **Its Q3** (is the nappe part of the question?): no.
- **Its Q2** (sheet or whole circle?): the sheet.
- The general answer is **the distance to the kind's own locus, ends included**. Behind an apex the nearest point is the apex, for a cone and a spindle alike.
- So the signed form that vanishes on the surface (`implicit_residual`) and the distance are two different things, and only the distance decides "on".
- `cone_elevation`'s nappe parameter goes. So does the double-cone reading in `contain`, `chart_distance`, `solid_contain` and `section_cert`.
- For fork 1 (extent): a plane near a cone's apex no longer has a two-branch hyperbola to confuse with a crossing line pair. Whether the curve passes through the apex vertex is still a question.

## For the orchestrator

- **One question for Ev**: is a cone one nappe, with the `[surfaces]` sentence as its rule? On yes, build it. On no, build alternative 1.
- **Order**: after PR 10890 (slope for half-angle), which edits most of the same lines. The change does not split well by reader. The distance above and the makers land first or with it.
- **The dispatched normal fix** (`honeone/cone-normal-nappe`) is still worth its reproduction and its test row. Its code would be replaced.
- **What needs care when building**:
  - import adopts a cone before its faces are known, so the file's cone must be held until its faces say which side they are on;
  - azimuth runs against the authored turn on narrowing walls, so rim images there take slope −1.
- **Not checked**: no kernel run; STEP's own text on a conical surface's extent; whether import should report splitting one record into two; every SSI and section arm for a hidden need of the far nappe. I found none in what I read.
- **Brief**: the branch `analysis/design-fork/cone-apex-reading` holds only a draw record, no problem statement or outcome.
- **Off the question**: correct `point-to-carrier.md` section 3B before the next fork uses it. `offset_nappe.rs`'s module doc still says `solid_contain.rs` has three nappe predicates, where the census counts one.

**Confidence**: a cone face lies on one nappe, `sure` given the two tier-3 rules. Revolve knows it, `sure`. The distance formula, `sure`. The half-cone over a bit on the face, `likely`. The axis over a signed slope, `likely`.