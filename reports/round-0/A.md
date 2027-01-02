# A sweep whose path leaves its plane: designer A

## Corrections to the premise

1. **What such a sweep means is already settled.** Ev agreed on PR 11954 (2026-12-28, "yes, sounds great!"): a sweep along a path is the solid its section covers, carried rigidly without turning about the path. It is built exactly, or within ε. A surface fitted through placed sections is a **loft**. That is `crates/sweep/README.md` `[sweep.frame]` today. Neither the brief nor the tracker row mentions it.
2. **The same PR told Ev what follows**: (1) `sweep_body`, the fitted sweep, goes, "the tour's spring becomes a screw, and its twisted duct a loft"; (2) the exact sweep learns to leave one plane, "so that a bent pipe can turn in any direction"; (3) a sweep along a free curve is built "when a part needs it". These are three rows in `work/lathe/`. Only the document's spelling of (2) is open.
3. **The four audit rows marked G2 are no evidence for an out-of-plane path.** All four call `sweep_body`.
   - Three are `twisted_duct` and its two shadow renders. By point 2 that body is a loft. `twisted_tube`, a loft on the same spine, is already YES\* in the audit, and `twisted_duct`'s montage cell was retired in its favour.
   - The fourth is the `springs` stop's left-hand spring. It was written on 2026-12-29, a day after Ev agreed that the fitted sweep goes, to show a wire that rolls against its axis. It too is a loft along a curve.
   - `Node::Loft` and `StationMove` (slides and spins from the first section) can place such sections, with the numbers worked out by the Python program. I read this and did not run it, the spring's 129 sections included.
4. **The real need is the one that no scene raises**: a tube or bar bent in more than one plane. Each of its walls is an exact plane, cylinder, cone, sphere or torus. `path_sweep` refuses it only by a check (`NotPlanar`). I found no part in the repo that asks for it either. I take it as real because it is ordinary mechanical work, and because Ev agreed to the kernel half.
5. **It is three questions, not one**: a chain of lines and arcs in space (ask now), a free curve (answered: not until a part needs it), and a helix as a leg of a path (not now, below).
6. `lily` is named in the brief as a scene to look at. It no longer waits on this gap.

## Recommendation

**A path in space is planar paths end to end, each turned about the tangent it starts along.** The document gets one new kind of value for it, and a planar `Path` stays what it is.

- **The value.** A *space path* (working name `SpacePath`; the name is open) is a first `Path`, then any number of further *stretches*. A stretch is a `Path` and a **turn**, an `Angle`.
- **How stretches join.** Each stretch starts where the last ended, along the direction in which it arrived. The turn is the angle, right-handed about that direction, from the last stretch's left to this one's. (A path's *left* is the side a counterclockwise turn bends toward, as `heading` already uses it.)
- **The sweep.** It reads a space path with the one `heading` it reads today, which says where the first stretch's left lies in the profile. A planar `Path` is read as a space path of one stretch, so a planar sweep is written as it is now.
- **The meaning** is `[sweep.frame]`'s, unchanged: a line leg an extrude, an arc leg a revolve, exact.
- **The kernel.** The plane check goes, with its two refusals (`NotPlanar`, `PlanarUndecided`).
- **The scenes.** `twisted_duct` and the left-hand spring become lofts and say so. No sweep in a document takes a free curve or a number of stations.

**Worked example.** A 20 mm tube with two right-angle bends in planes at right angles, bend radius 30 mm:

```text
a = path: line 100, tangent arc 90° left r 30, line 50
b = path: arc 90° left r 30, line 100
route = a, then b turned 90°
sweep(ring, route, heading 0)
```

The tube sets off along +z, bends toward +x, runs 50 mm, bends toward +y and runs out 100 mm. Its volume is the ring's area times (250 + 30π) mm. With the turn at 0 it is a planar U, the same body as one path of five legs. At 180° it is a planar Z. A slider through any of these never refuses for being nearly planar. Today none of it can be written except the planar cases.

**The argument in one line:** every chain of lines and arcs in space is planar stretches hinged on their common tangents, so one angle per hinge is exactly the information that a planar path lacks, and nothing else changes.

### Why it is right as a final state

- **It is complete.** Each line or arc lies in a plane with the tangent at its start, and two smoothly joined legs share that tangent, so one angle relates their planes. A sharp corner lies in the plane of its two directions. (One inconvenience, below.)
- **The numbers stay intrinsic**, which is `[variables.kinds]`'s principle for a `Path`: read only against each other. The turns relate the route to itself and `heading` relates it to the section. Those are two facts, held in two places. They are also what a tube bender is given: length, rotation, bend.
- **The route is a value that two sweeps can share**, as a planar path is. A pipe and the clearance channel cut for it read one route, so adding a bend moves both. `[intent.stored]` asks for that.
- **Bad states cannot be written.** A screw's outline (`ScrewStance::Around`) also reads a `Path`, and it must lie in a plane with the axis. Since a space path is another kind, no screw can be handed one. That is `[unrepresentable]`, and LQ3(a)'s reason for keeping paths apart from profiles.
- **The PATHS algebra is untouched.** Every written point is still in one flat drawing, every stretch is drawn by the planar editor, and PATHS-DESIGN §7 ("paths that leave their plane" out of scope) stays true.
- **Nothing decides planarity.** No verdict hangs on a turn being near 0. The one reading left is whether two consecutive arcs turn about one axis, which `path_sweep` already takes with the tilt included (`coaxial`).

### What it leaves awkward

- **A sharp corner exactly where the plane changes** needs a straight piece before it in its own stretch, because a path has no corner at its start. So a mitred frame splits a straight side into two lengths. The body is the same, since consecutive lines are one slab. Between two arcs with no straight there is no spelling. If people meet this, a stretch may later start with a corner. I would not build that first.
- **The far end is derived.** An author who must reach a given port works the lengths out, or asserts where the end lands. The waypoint form below is the answer if that turns out to be common.

It is reversible: a stretch list is plain data, and another way to write a route can join as a form later.

## Ratified text

Ev's sign-off is needed for these, and the PR's diff would be the first two:

- **DESIGN `[variables.kinds]`**: add the kind beside `Path`. Suggested principle: "A path in space is planar paths end to end, each starting along the direction in which the last arrived and turned about it by a stated angle." The sentence on what a sweep reads takes "a path, planar or in space, and a heading".
- **`[sweep.frame]`**: the *Not yet* for a chain that leaves one plane names the document's half too.

Provenance: the planar `Path` is from PR 8438. Ev's words there are "this all makes sense", about the exact solid. `work/pydoor/log.md` records the designers' scope as "planar now, with `helix` later", so *planar* was a stage and not a principle Ev asked for. PR 11954 then told Ev the sweep would leave the plane. I propose no change to the meaning of a sweep, to parallel transport or to PATHS.

## Alternatives, and why each lost

1. **A list of (path, heading) on the sweep itself, with no new kind.** The closest. It is smaller, and each heading says directly which side of a rectangular section faces into the bend. It loses because the route is then no value: a pipe and its channel each hold the list, and adding a bend to one leaves the other behind. Its headings also mix the route's own shape with how the section stands to it. Take it if Ev wants no new kind.
2. **A `fold(angle)` step inside the PATHS chain.** One chain, no list. It loses because every later written point would be in a plane that an earlier step turned, against PATHS' "no step changes what another step means" and "every written point is in the profile's own coordinates". Every reader of a `Path` that needs it flat (a screw's outline, the 2-D editor) would also need a run-time check.
3. **Points in space with a bend radius at each** (a routed polyline, as many CAD programs offer). Natural for reaching a port. It loses as the first form: it cannot write a 180° bend, whose two straights never meet, nor an arc that is not a rounded corner. It also needs a written 3-D point, while `[variables.poses]` says no pose is free. It can join later as a second form of the same value (`[recipe.forms]`), once someone has to hit ports.
4. **A free 3-D curve (interpolated or NURBS) as a path now.** Its walls would be a new kind of certified fit. Ev has agreed that it waits for a part, and the only scenes that wanted one are lofts. Storing sampled points of a known curve would also be a derived number in place of the written one, against `[intent.stored]`.
5. **A helix leg now.** An ordinary spring, and a wire of round section along any helix, are a screw already. What is left is a helix joined to straight legs, as a torsion spring has. That is real, but no row asks for it, its walls are fits, and how a screw hands over to a leg is a design of its own. In this design it would be a stretch of another sort, so nothing here blocks it.
6. **Bring the fitted sweep into the document**, with stations and a degree. It would turn the audit green, and reverses PR 11954 for the sake of demos.
7. **Do nothing: a bent tube is several sweeps placed and united.** Coherent, and possible today. It loses because the author restates each joint as a placement, and smooth joints that one construction makes exact become coincidences between bodies.

## Framing, and confidence

**I reject half the framing.** The row reads as one missing thing that blocks four stops. Those four are a fitted sweep on its way out, and the missing thing is a bent tube that no stop shows.

| Claim | Confidence |
|---|---|
| The meaning is settled, and a free curve waits | sure (Ev's comment on PR 11954) |
| The four G2 rows are lofts | sure by PR 11954 for `twisted_duct`, likely for the spring |
| Each can be written from Python as `Node.loft` | likely (not run; the loft spaces its sections by its own rule, so the scene must itself become that loft) |
| Planar stretches and a turn is the right form | likely |
| A value of its own, not a list on the sweep | likely; the closest call here |
| `path_sweep` needs little beyond dropping the check | likely (read, not run; the lathe row says the same) |
| The need is real | likely; no part in the repo shows it |

## For the orchestrator

- **Ask Ev one question**: whether a path in space is written as planar paths, each with a turn, as a value of its own. The rest is settled or yours.
- **Split the PYDOOR row.** Its demo half belongs with `work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md` (P1). Its path half is a new row beside `work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md`, and P2 like it, since it unblocks no stop. That lathe row already says that the document's `Path` "is a step of its own".
- **Stale or in conflict, not filed**:
  - the fitted-sweep row's *Done when* calls the tour's spring a screw, but `springs` now also holds one that is not. The comment above `on_a_path` there, and the audit's G2 text, both blame the planar path;
  - the PYDOOR row's title still names `projectbox`'s spring, which has left that scene;
  - the `springs` stop presents its left-hand spring as "along a path". As a loft its note must change, and the contrast it draws (carried without turning, against turned by a screw) still holds for the frames it places.
- **A demo worth having**: a tube bent in two planes, with a block that its channel is cut through.
- **Not checked**: PR 10203's comments; whether names of walls (by leg) need the stretch's id as well as the leg's. I assume that they do, minted as `LoftSection`'s ids are.
- A `git log -S` I ran over several files made the blobless clone fetch and repack itself. I stopped it. No file changed.
