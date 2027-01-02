# A sweep whose path leaves its plane

## Recommendation

**A document's path may be folded: at a joint between two legs, the plane that the rest of the path is drawn in turns about the direction the path arrives along, by an angle the author writes.** One new PATHS step, `fold(φ)`. A section swept along it is the same solid as today (carried rigidly, turning about no tangent), and every wall stays exact: a line leg extrudes, an arc leg revolves.

**Nothing else is added.** No spline leg, no helix leg, no path through 3-D points. The scenes that raise the row do not need one (below).

**A planar outline gets its own kind, `Outline`.** A screw that stands around its section reads a `Path` today as a flat outline of material, which is not a curve to travel along. Once a path can fold, the two differ.

*Why:* a chain of lines and arcs in space is exactly a flat chain plus one angle at a joint. So this adds the one number that is missing, and every existing step, joint rule and wall keeps its meaning.

Confidence: **likely** on the whole. **Sure** on adding no free curve or helix now; **likely** on the fold as the form; **likely** on the second kind; **unsure** on the word `fold`.

## The premise, corrected

1. **Most of this is already decided.** Ev agreed to PR 11954 on 2026-12-28 ("yes, sounds great!"). Its "What follows" says: the fitted sweep goes, "the tour's spring becomes a screw, and its twisted duct a loft"; the exact sweep "learns to leave one plane, so that a bent pipe can turn in any direction"; a free curve "is built when a part needs it". The PYDOOR row and audit gap G2 do not reflect it. Left open is only **how a document writes a line-and-arc path that leaves its plane**.
2. **None of the four audit rows needs an out-of-plane path.**
   - Rows 21 to 23 are one body, `twisted_duct`, a section skinned through 17 places along a twisted cubic. By `[sweep.frame]` that is a loft. `Node.loft` takes later sections by slides and spins. Row 48, `twisted_tube`, lofts along the same cubic and is already YES\*, "stations written as numbers". These three become YES\* the same way.
   - Row 59's left spring follows a helix on purpose, to show what the frame law does. It uses `sweep_body`, which is to be removed. No part wants it; the spring people want is the screw beside it, which a document writes.
   - So **my recommendation closes no audit row by itself**, and the rows are no argument for it.
3. **It is several questions.** (a) Bent tubes, lines and arcs in several planes: a real gap. (b) Free curves: no known need. (c) A helix: answered by the screw, except for a coil that runs on into straight leads (below).
4. **Is (a) real?** Likely. Tubes, pipe runs, rails and bent-rod frames are ordinary parts, and bending shops specify them as feed length, rotation between bend planes, and bend angle. But no part in the repo has asked. `work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md` (P2) asserts it, and Ev approved the kernel half on that ground. P2 fits better than P1.
5. **"Cannot say so" is a little strong for (a).** By reading, not tried: a bent tube can be made from planar sweeps placed end to end and united. That writes cuts nobody meant and restates the section's seat at each joint, so it is a workaround.
6. Two neighbours are also settled. The square-wire spring row is closed. The ellipse-leg row asks what the exact solid is stored as, and `[sweep.frame]` now answers: a fit certified within ε, so it belongs with `work/lathe/a-sweep-along-a-free-curve-has-no-certified-wall.md`.

**What the issue is evidence of:** `Path` was made planar on PR 8438 because "out-of-plane" was taken to mean "helix", which raised a question about the motion law. The screw and PR 11954 have answered that. What remains is a curve in space whose bends lie in different planes, and the document has no number for the angle between two bend planes.

## What a fold means

- **The path is drawn flat and then folded.** `fold(φ)` stands at the end of a leg, before the step that says how the next leg leaves (`tangent`, `turn`, a leg to a point). Everything after it turns rigidly by `φ` about the arriving tangent, counterclockwise seen looking back against the travel. The joint keeps its kind: a fold moves no point of the joint and bends nothing.
- **Written points stay in the path's own flat coordinates**, those of the drawing before it is folded. So PATHS' rules that a written point is in the profile's coordinates, and that no step changes another's meaning, both hold. The walk still carries a position and two bearings; the fold is data of the joint, as a corner's turn is.
- **It is the sweep's `heading`, later on.** `heading` is the angle, about the section's normal, at which the path's plane stands at the start. A fold adds `φ` to it from that joint on. In `path_legs` (`crates/editor-core/src/eval/wire.rs`) the heading is one constant vector from which every turn's axis is built; a fold rotates it. No new motion law enters.
- **The section does not turn.** Only the bend plane does. A section that rolls about its path is the separate form that `[sweep.screw]` leaves room for. Hence not `roll` or `twist`.
- **Continuous through 0.** `fold(0)` is legal and is the flat path; `fold(half a turn)` bends the other way in the same plane. A slider through 0 never changes the path's structure. Walls that become one surface there merge by the existing rule, and an angle in the tolerance band can refuse as such merges do today.
- **Refused or unwritable:** two folds in a row, a fold at the start (that is `heading`), a fold with no leg after it. All are step order, so the typed chain excludes them.

**Worked example.** A tube of section area `A`, centred on the path, heading 0:

```text
start(0,0).angle(0).line(100)
  .tangent().arc_to(Sweep{30, Left, 90°}).tangent().line(80)
  .fold(90°)
  .tangent().arc_to(Sweep{30, Left, 90°}).tangent().line(60)
```

It leaves along the profile's +z, bends to +x, runs 80, bends to +y, and ends at (140, 90, 130). Its volume is `A·(240 + 30π)`. Today `path_sweep` refuses it, `NotPlanar`, and the document has no spelling. Turning the last bend is one edit of one angle. Without the fold the last leg would run along −z.

## Why `Outline` is its own kind

`VarKind::Path` has two readers, already told apart as `OperandSlot::Path` and `OperandSlot::Outline`. A sweep travels along it. `ScrewStance::Around` reads it as half a thread's outline in a plane that holds the axis, and its two sides are material and air.

A folded chain has no meaning as an outline. With one kind, that slot needs a run-time refusal; with two, it cannot be written (`[unrepresentable]`, "one sentence per type"). They share the flat chain: an `Outline` is a flat chain, and a `Path` is a flat chain with folds. That is the shared part `[one-way]` asks for.

Cost: an author chooses between two nodes for an open chain. They choose by purpose anyway. If Ev prefers one kind, the fold still stands, and a folded path in that slot refuses by name.

## Ratified text to change

- **DESIGN `[variables.kinds]`, `Path`.** Ev approved "planar" on PR 8438 as part of an agent-written design, which said out-of-plane paths "wait for their own ruling". This is that ruling, not a reversal. Proposed text:
  > A **`Path`** is an open chain of legs, drawn flat and folded: at a joint, the plane of the legs that follow may turn about the direction the path arrives along. Its numbers are read only against each other. [the sweep sentences as they stand] An **`Outline`** is a flat open chain, which a screw closes about its axis.

  Legs today: line, arc, ellipse arc.
- **PATHS-DESIGN:** §7 drops "paths that leave their plane"; §3 and "The open end" gain the step; §2 says written points are in the flat drawing.
- **`[sweep.frame]`:** nothing in the rule. Its *Not yet* on planes goes when built.
- LIBRARY-DESIGN LQ3 stands as written.
- **`[sketches]`**, not built and about profiles only: if relations ever reach a path, one that spans a fold would measure the flat drawing. They should be limited to one flat stretch. Nothing to write now.

## Alternatives

**Leave paths planar; lofts and screws cover the scenes.** Coherent, and it closes G2. It loses because a bent tube is then a union of pieces or a loft that only approximates arcs, while the kernel can build it exactly. *Choose this if Ev wants a part to ask first*; the fold can be added later with nothing to undo.

**A path through points in space, with a bend radius at each.** The strongest rival, since people route pipe this way. It loses as the base form:
- where three points are collinear the bend plane is undefined, so a straight run is a singular case;
- each bend's plane and angle are derived from nine lengths, so "turn this bend 10°" moves every later point;
- it is a second path language with its own joints and tangency rules.

It can join later as another authored form lowering to the same folded chain (`[recipe.forms]`), when someone must hit a given end point. That case is the fold's real weakness: the end is computed, not written.

**Put the angle on the sweep:** a list of planar paths, each with its own heading, each starting where the last ended. No new step, and `Path` stays planar. It loses because the curve's shape then lives in the sweep that uses it: a pipe and its insulation along one route would state every fold twice. It also cannot put a sharp corner at a change of plane without cutting a straight leg in two, since a path cannot open with a corner.

**Draw each planar piece on its own frame in space.** Joints become coincidences to check, not constructed, against `[variables.poses]`. It also ties a path to a space, when its numbers should be read only against each other.

**A spline leg, or a curve through points.** PR 11954 settled that this waits for a part. It needs a certified wall that exists only on paper. It is not ruled out: a later flat spline leg would take folds as any leg does, though a curve with torsion everywhere would need a leg of its own.

**A helix leg.** As a path law it gives the spring nobody wants: a square wire rolls by `2π·sin α` a turn. The ordinary spring is a screw. One real case is left: **a coil that runs on smoothly into straight leads or hooks** (a tension spring, a heating coil). For a round wire both laws give the same solid. Nobody has asked, and it is better posed as joining a screw to a path than as a leg. Worth a P3 row.

**Keep stations in the document** (a sweep with a station count): rejected by Ev in PR 11954, since the body would depend on a number no author can choose.

## Reversibility

Adding `fold` is easy to undo: a document without one is unchanged. Any later form (points with radii, a spline leg, a rolling section) builds on it. Splitting `Outline` from `Path` is easy before release and harder after.

## For the orchestrator

**One `[ev]` question, with a second under it:**
1. May a document's path fold at a joint? (yes: build it; no: the path stays planar, and the PYDOOR row closes on lofts.)
2. Is a flat outline a kind of its own?

**Needs no ruling:**
- Re-scope `the-klein-loop-sweep-has-no-document-spelling`: its scenes move to `work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`. What is left is the fold, blocked on the LATHE row for `path_sweep`.
- Correct G2's wording in the audit.
- Decide the left spring in `springs`. I would drop it, or show the frame law on a folded square bar, where the sweep is exact and a document writes it. Skinning a helix through 129 typed stations shows nothing about a sweep. PR 11954 predates this stop (2026-12-29), so the plan "the spring becomes a screw" does not cover it.
- Merge the ellipse-leg question into the free-curve row.

**Not checked:**
- That `path_sweep` builds once `NotPlanar` is removed. From reading, the check is the only place that assumes one plane, and each turn's axis lies in the section's plane whatever the fold. The LATHE row says the same, also untried.
- That `Node.loft` builds `twisted_duct` at its 17 stations. Inferred from row 48, which itself has no Python test.
- The united-pieces workaround.
- How the viewer would show a fold. Today it edits a path flat and does not draw it where the sweep stands it (`a-sweeps-path-is-not-drawn-where-the-sweep-stands-it`). With folds that matters more, since the flat drawing no longer looks like the part.

**Known gap that grows:** a path that passes through itself builds an overlapping body (`work/lathe/self-overlapping-spines-build-and-validate.md`). Folds give more ways to do it, and the flat drawing will not show it: a drawing that crosses itself may be fine once folded, and the reverse.
