# Designer B: a sweep whose path leaves its plane

## Recommendation

**A document's `Path` stays one open chain drawn flat in the PATHS steps, and gains one step, a fold: "from here on, the rest of the path is turned about the path's direction at this point, by this angle".** A path with no fold is today's planar path. A sweep along a folded chain of lines and arcs is exact, from the walls `path_sweep` already builds. **Nothing else is added to the document now**: no helix leg, no 3-D spline, no interpolated curve. Those legs wait for the certified wall that `[sweep.frame]` already promises and for a part that wants one. Confidence: **likely**.

Reason in one line: what the sweep *means* is already ratified for every path, so the only open thing is how a path that leaves its plane is written, and a fold writes the one class that has a real need
(a tube bent in two planes) with no new vocabulary, no number read against the world, and no state that can be written wrong.

## Corrections to the premise (§1)

1. **"What should it mean" is not open.** `crates/sweep/README.md` `[sweep.frame]` says a sweep along *a path* is the solid its section covers, carried by parallel transport, built exactly where the surface exists and otherwise as walls certified within ε. Ev approved it on PR 11954 ("yes, sounds great!", 28 Dec). It lists "a chain that leaves one plane" and "a leg that is a free curve" as *Not yet*, with rows in `work/lathe/`. Only the document's spelling of the path is undecided. *(sure)*
2. **It is three questions, divided by the wall, not one.** (a) a chain of lines and arcs that leaves its plane: every wall is exact and exists; (b) a helix leg, and (c) a free-curve leg: both need a fitted wall certified against the carried frame, which nothing builds (`work/lathe/a-sweep-along-a-free-curve-has-no-certified-wall.md`, P2, cost H, "no part has asked for one"). *(sure)*
3. **The four NO rows are all (b) or (c), and none is a part.** They are two bodies. `twisted_duct` (three rows) follows a twisted cubic chosen *because* no run of revolves reaches it (`skinned.rs` header). The `springs` stop's first spring is there to show the spring one does not want; the ordinary one is a screw and is a document. The row's P1 comes from counting stops. The class with a plain need, (a), a bent tube or pipe run (`work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md`), has no tour stop and sits at P2. *(likely: I looked at the tour and the tracker, not at anyone's parts)*
4. **Both scenes are, by a ratified ruling, not sweeps today.** PR 11954 and `work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md` (P1) say `sweep_body` goes, "the twisted duct … lofts", "the tour's spring a screw". `springs.rs` was written a day later and calls `sweep_body` for the helix spring. So G2's four rows are bodies the kernel itself does not yet build as what the audit calls them. *(sure of the texts)*
5. **The kernel door is already spatial in form.** `path_sweep` takes legs in the section's own coordinates: a line, or a turn about an axis *lying in the section's plane* (PR 8475's body). In space an arc's axis always lies in the plane across the path, so a chain out of one plane is the same legs with axes that are not parallel. Planarity is one check (`NotPlanar`), and the lathe row reads the construction as not depending on it. *(likely: read, not run)*

## What the issue is evidence of

`Path` means two things: *a chain of legs a section can be carried along* and *a drawing in one plane*. The second is how the first is written today, and DESIGN states it as what a path is. The kernel's definition outgrew it on 27 Dec.

## The design, as a final state

**Principle.** A path's numbers are read only against each other (DESIGN `[variables.kinds]`), and it is one vocabulary with the profile's (LIBRARY-DESIGN LQ3(a), Ev, PR 362). So a path leaves its plane by a statement about itself: where it folds, and by how much.

**The fold.** Between two steps of a path its author may write `fold(angle)`. The path is drawn flat, in its one 2-D chart, by exactly the steps it has now (typestate, tangent steps, fillets, all unchanged). The path in space is that drawing with everything after each fold turned rigidly about the line through the fold's point along the path's direction there, right-handed about the direction of travel. *Current means, not principle:* the step's name; the sign; at a corner the direction is the one the path arrives by.

**What it lowers to.** One reading, as `[recipe.forms]` asks: the chain of legs in section coordinates. Today `heading` (on the sweep) says which way in the profile's plane the path's left lies. A fold of φ adds φ to that direction for every later leg, because the carried section turns about no tangent and, within a planar piece, only about that piece's normal. So the fold angle *is* the angle between the two bend axes in the section's coordinates. `heading` stays on the sweep (it relates path to profile); folds stay in the path (they relate the path to itself). Each angle lives with the thing that owns both of its ends.

**Worked example.** A tube: straight 100, bend left 90° at radius 30, straight 50, `fold(turn/4)`, bend left 90° at radius 30, straight 80. Drawn flat it is a U. Today only the U can be written; to get the second bend out of the first bend's plane an author has no step, and `path_sweep` given such legs refuses `NotPlanar`. Under the proposal the second bend rises out of the first's plane: the first bend is a revolve about an axis along one direction of the section's plane, the second a revolve about the direction a quarter turn from it, the three straights are extrudes, and the volume is the section's area times 260 + 2·(π/2)·30 when its centroid is on the path. **The section does not roll at the fold.** A fold turns where the path goes next, not the section; a section that turns about its path is the "further form" `[sweep.screw]` names, and is not this.

**What it makes true.**
- Every written path is a path: no fold angle gives a chain that is not one. (A 3-D spelling has to check that each arc is planar and each tangent join is tangent.)
- A planar path is the path with no fold, not a second kind, and has one spelling.
- The viewer can show and edit the flat drawing; a fold is one angle slot, so a drive over it bends the tube and every wall stays exact.
- It is how bent tube is specified in practice (feed, rotation of the plane, bend angle).
- `path_sweep` needs no leg it does not have.

**What it leaves possible that should not be.** A fold anywhere along a straight run means the same as one at either end of it: several spellings of one shape, of the kind a line split in two already is. A fold on a path that is only lines after it does nothing. Neither is a wrong state.

**What it does not do.** It writes no helix and no space curve with continuous torsion. That is right for now (premise 2–4), and it forecloses nothing: such a leg joins the same `Path` later, and its meaning is already `[sweep.frame]`'s. A helix is the curve of constant curvature and constant torsion, i.e. an arc leg folded steadily along its length, so the model extends; whether people would *author* one that way or by axis and climb is a `[recipe.forms]` question for the day a part asks. A free space curve through points will need a third coordinate in the path's chart; I did not design it, since nothing needs it and no wall carries it.

**Reversible?** Yes. A fold is one step variant; a 3-D form can join the family beside it later and lower to the same legs.

## Ratified text I would change (§2)

- **DESIGN `[variables.kinds]`, `Path`**: "a planar open chain" becomes an open chain drawn flat that may fold; and "A path sweep is the exact solid the section sweeps" gives way to `[sweep.frame]`'s sentence (exact where the surface exists, otherwise certified within ε), by reference and not by a second copy. Today the two pages describe one thing differently, and the later one is Ev's. Provenance: `[sweep.frame]` is Ev's approval on PR 11954. The `Path` sentence I could not trace (a `-S` search on DESIGN.md timed out on the blobless clone); PR 8475, which built the planar sweep, has no comment by Ev. **Assumed: agent text approved in passing.** This is a change to what a ratified clause decides, so it waits for Ev.
- **`[sweep.frame]`**: only its *Not yet* for the out-of-plane chain goes, when built.
- **LQ3(a)** is kept, and is the argument.

## Alternatives, and why each lost

1. **Leave it: a document path is planar for good.** Coherent only if `[sweep.frame]`'s promise of an out-of-plane chain is withdrawn. It leaves a two-plane tube unsayable although each wall of it exists and is exact. A refusal that removes nothing wrong.
2. **3-D steps: `line_to`, tangent arc, arc through points, with 3-D points in a chart of the path's own.** The general-looking form, and it would carry a spline through points. It lost because it is a second copy of the PATHS vocabulary (against LQ3), it admits unwritable states that need refusals (a line after an arc is tangent only if its end lies on one ray), and the planar path becomes the case "all third coordinates zero", a second spelling. If authors turn out to state routes by corner points and a bend radius, it can join as a form; build it then.
3. **A path through the document's `Point` poses, or along a body's edges.** Puts the path in the world, so where the sweep starts is stated twice, by the profile's frame and by the path, and the two must agree or refuse. "Sweep along this edge" is a real habit, but it is a form of the *motion* (beside `Path` and `Screw`), not of `Path`, and nothing has asked for it.
4. **Several planar paths in a row, each with its own heading, listed on the sweep.** The same geometry as folds. It lost because the path stops being one value that can be named, shown and reused, and the sweep node takes on the path's structure.
5. **A helix leg or an interpolated 3-D curve node now (the row as first filed).** An interpolated curve stored in a document is a derived value in place of the written one (`[recipe.forms]`), and swept by stations it is the fit PR 11954 renamed a loft. A helix leg needs the certified wall first. Both would be non-test code built for two demo bodies.
6. **Write the helix spring as a screw with a stated roll.** That is the other need (`[sweep.screw]`'s "path whose section rolls by a stated rule": a handrail), not a path that leaves its plane.

## Is this a question for Ev at all?

One part is: widening what `[variables.kinds]` says a `Path` is. The meaning of the sweep is settled, the order of building is sequencing, and the fold's name and sign are current means.

## For the orchestrator

- **The recommendation flips none of the four audit rows.** I think that is correct and should be said to Ev plainly: G2 as counted is "a fitted wall along a curve with torsion", which is the lathe free-curve row, and the audit should point there. The pydoor row would then reduce to the document half of the lathe out-of-plane row ("The document's `Path` is a step of its own"). Whether a tour stop for a two-plane tube is wanted is yours.
- **Conflict to settle off this fork:** `springs.rs` (`on_a_path`) calls `sweep_body` after the ruling that removes it. When it goes, that spring is either a loft through placed sections (its roll of `2π·sin α` a turn is still what the stations show) or waits for the certified wall.
- **Stale:** `work/pydoor/a-path-sweep-refuses-an-ellipse-arc-leg.md` carries `design: true` and says what the solid "is to be stored as … is a design question". `[sweep.frame]` answers it: a certified fit. It is a planar case of the free-curve wall row.
- **Not checked:** that `path_sweep` builds with non-parallel axes once `NotPlanar` is lifted (wall collapse and slab merging across a fold; a fold between two coaxial-looking turns); whether a carried self-crossing check assumes one plane; what the viewer needs to draw a folded path.
- **Missing context I assumed around:** who wrote the `Path` sentence in DESIGN; whether anyone outside the tour has asked for a swept hose or cable.
