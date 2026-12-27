# Review of PR 11790: the lily's bud is an ovoid, and wall 4 is deleted

Head `52893a1245`, against `7ff232b602` (the merge base with `b45a151da6`).

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 6 NOTE.

The geometry is right and nothing else in the scene moved. The three MINORs
are text: the scene's own printed words, one test comment, and one gap that
the register does not list.

## Findings

### MINOR

**M1. The scene still says that it has no spheroid.** DEMONSTRATED (the text
is in the tree, and each bud stores a `Surface::Spheroid`).
`demos/tour/src/lily.rs:1562-1564`, in the note that the tour prints:
"everything else is torus, sphere, cylinder, cone and plane exactly,
parameters included". `:1576`, in the story: "torus/sphere/cylinder/cone/plane
exact to the stored parameter". Both lists were complete at the base and are
now false for three of the thirteen bodies. `:1552` also says that the bud is
a revolve "of that same meridian", with no word of the stretch; the module doc
was updated for this and the note was not.

**M2. The sepals' test says that it reds without the half turn, and it does
not.** DEMONSTRATED. `demos/tour/tests/lily.rs:956-959`: a sepal at angle zero
"would ... reach 0.027 m inside" the bud, "and this reds without it". With
`plant`'s 180 degrees made 0, `the_sepals_stand_outside_the_globe_they_are_tangent_to`
passes. The sepal's nearest vertex is then at 2.08 of the way out of the
nearest ovoid (1.0 is its wall), and at 2.56 of the old ball. Turning the
stored sepal through a whole turn in steps of a degree finds no angle where it
enters either shape, at a vertex or between them. (The test was run at the
head; the ball's numbers and the turn are worked out from the stored bodies.)
So the comment was already false at the base, and the PR did not cause it. The PR rewrites the loop
below that comment and its body says that the claims are the same, so the
sentence is best corrected here. As the scene stands, this half of the test
guards a clearance of about a metre.

**M3. The register misses the walls that the other sweeps owe an ellipse
arc.** BY-INSPECTION. `docs/KERNEL-VERBS.md:68-69` lists the revolved wall of
an arc that is off the axis or tilted. Extrude, loft and sweep refuse every
ellipse arc too (`ExtrudeError::EllipseUnbuilt`,
`crates/sweep/src/extrude.rs:394`; `SegmentError::EllipseUnbuilt`,
`crates/sweep/src/skin.rs:224`), and no line of the register says so.
`crates/profile/README.md` does, beside the revolve's. The row exists:
`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`.
It is not a spheroid's gap, but it is the same gap as the fifth bullet's, and
a reader who finds that bullet will take the list as whole.

### NOTE

**N1. No test holds the bud's radii or that it is longer than wide.**
BY-INSPECTION. The tripod's test reads the stretch from the constant that the
scene is built with (`demos/tour/tests/lily.rs:1024`), and the radii are read
only for the sepals' clearance, which is far from its limit. So any
`BUD_STRETCH` but 1 passes, one under 1 (a flattened bud) included. The base
held no radius of the bud either, so nothing is lost.

**N2. "A vertex is outside" is as weak as before.** DEMONSTRATED for the
shipped pose. It says nothing of the sepal between its vertices, nor of the
cone below the belly, as the ball's did not. In the shipped pose neither
matters: over the sepals' meshes the nearest point is at 9.3 of the way out
(10.7 at the vertices), and no sepal is nearer a bud than about 1.05 m.

**N3. `BUD_TOP`'s doc does not say that it is before the stretch.**
BY-INSPECTION. `demos/tour/src/lily.rs:1318-1322` calls it the "truncation
height". The belly is cut at `BUD_STRETCH * BUD_TOP`, 0.1695 m. `meridian`'s
doc says so; the public constant's does not.

**N4. The tour's STEP comment is behind.** BY-INSPECTION.
`demos/tour/src/lib.rs:734-737` says that every surface leaves as an exact
native elementary entity of five kinds. The buds leave as a
`SURFACE_OF_REVOLUTION`. This is the first tour body that does.

**N5. "Shell" is not named among the gaps.** BY-INSPECTION.
`docs/KERNEL-VERBS.md:62` says "an offset". The row says that a shell and a
push of a face wait on it, and shell is the word that a user looks up here.

**N6. The body's count of the tour's suite is not the one that I get.**
DEMONSTRATED. It says 116 of 116. The test binary at this head lists 134
tests, one of them ignored. I did not find what was left out.

## What was asked

**1. The bud is the ovoid that it says: yes.** DEMONSTRATED. All three
segments, read off the stored body:

| | |
|---|---|
| radii | 0.125 and 0.1875, exactly |
| joint with the disk | 0.169500 up the axis, 0.053442 out; on the ovoid to 1.2e-15 |
| joint with the cone | 0.142500 down the axis, 0.081240 out; on the ovoid to 8e-16 |
| lip | 0.3625 down the axis, 0.014 out; 0.532 m from attachment to lip |
| tier 3 | passes |
| volume | 0.0058628793396158 m³, pad 0; the closed form, worked out apart, gives 0.0058628793396158 |
| mesh | `check_mesh` passes at 1e-2, 1e-3 and 1e-4 (84, 474, 3796 triangles) |
| STEP | writes, with one `SURFACE_OF_REVOLUTION`; import refuses it typed, as the row says |

The same at ε 1e-6, 1e-9, 1.37e-12 and 1e-12. At the default K of 10 the
kernel admits no ε under 1.37e-12, and it falls back to 1e-9 when asked for
1e-12. The run at 1e-12 therefore took `CAD_AMBIGUITY_K=14`.

**The flower is the body that it was.** DEMONSTRATED. The whole stored state
(`{:#?}` of the body) and the STEP text of each of the thirteen bodies were
compared with the base's at ε 1e-9. The lantern and nine others are the same
byte for byte. Only the three buds differ.

**2. Nothing else speaks of the lily's wall 4 as standing.** DEMONSTRATED by
`git grep` over the tree. What is left is in `work/`: dated log lines, the
ovoid's rows, and `work/meta/m6-carried-items-register.md:41`, which already
says that wall 4 is deleted. The other hits are the teapot's and the Klein
bottle's own fourth walls. The lily's walls keep their numbers, which already
had holes, and nothing counts them. For the bud's shape, see M1.

**3. The two tests claim what they did, and each can go red**, the second for
fewer reasons than it says (M2). Mutants of `plant`, with the tests untouched:

| mutant | tripod | sepals |
|---|---|---|
| none | pass | pass |
| stretch 1 (a ball) | red: no spheroid | red: no spheroid |
| stretch 1.6, 0.6, 4 | red: the necks part | pass |
| tilt 6 degrees | red: the lean | pass |
| sepals' half turn removed | pass | **pass** (M2) |

**4. The five gaps are true and their rows exist.** The STEP import is
DEMONSTRATED. The rest are BY-INSPECTION: `intersect::route` marks every pair
with a spheroid as not implemented; `OffsetError::Spheroid`; the blend's
`reach.rs` has no distance to one; `PropsError::KindUnbuilt` for a face that
is no iso rectangle; `RevolveError::EllipseUnbuilt`. One is missing (M3).

**5. The picture is sound.** DEMONSTRATED. I drew the lily with
`render.sh --matplotlib`, and the bud alone from the front, the back, below
and above, beside the base's. The bud is a longer, slimmer body on the end of
the pedicel, and its three segments nest and part at the tips as they did.
Nothing is torn or floating, and nothing cuts through it. In the front view
the pedicel's end is drawn over the belly. That is the renderer's drawing
order: past the attachment the pedicel lies inside the segments, but for a
sliver within 1.7 mm of it that the base has too.

## Style

Questions exercised: Q1, Q2, Q3, Q4 of `docs/prompts/reviewer-style-lane.md`.

- **One list of kinds, written by hand in three places** (`sure`; matters
  most). `demos/tour/src/lily.rs:1563`, `:1576` and `demos/tour/src/lib.rs:736`
  each list the exact kinds. A new kind makes each false and nothing notices
  (M1, N4). Other scenes' notes are where I would look for more.
- **The meridian is described four times** (`likely`): the module doc, the
  note, the story and `bud`'s doc. This change updated two of them.
- **`meridian` takes six bare `f64`s in a row** (`likely`), `globe, stretch,
  top, mouth, lip_r, lip_drop`, two of them measured before the stretch and
  one, `lip_drop`, after it. A swap compiles. The doc says which are before,
  and does not say that `lip_drop` is after. The stretch adds one more to a
  list that already needed a lint allowed.
- **"The last is the run-tolerance witness"** (`unsure`),
  `demos/tour/src/lily.rs:338`: the allowance's reason explains one argument
  of eight. It is copied from `lantern`'s.
- **The error texts still speak of a globe** (`unsure`): "lantern belly rides
  the globe" is what a failed bud would print.
- **`ovoid_of` is a better reader than `sphere_of` was** (`sure`): it asks for
  exactly one such face, where the old one compared several within 1e-15.
- **The test's failure message** (`unsure`), "a vertex is inside ...'s ovoid,
  0.9 of the way out", gives a ratio where the old one gave metres.

## Run, and not run

Run, in a dev build at this head: the lily's 14 tests (all pass, ε 1e-9); the
probes above; `scripts/work.py lint` (0 problems). The scene for the renderer
was written from the kernel's meshes by a script, not by the tour's binary.
The probes and mutants are not committed.

Not run: the tour's other 120 tests, the whole tour's binary, clippy, the
plant at `Probe`, FreeCAD, and the committed render lanes. The PR's hosted
frames are not drawn yet, and need the look that its body asks for.
