# TESSLANE — the plan

The slate is the item files beside this plan
(`python3 scripts/work.py status --program tesslane`); live state is
the tail of `log.md`.

## Charter

A body that builds, passes the tiers and measures is drawn, or refused
typed with a reason that names what is not built yet; and each lane
meshes as coarsely as its own worst-triangle theorem allows
(`crates/mesh/README.md`, `[mesh.sizing]`). The standing goal this
serves is authoring arbitrary geometry through the UI: a body the
viewer cannot draw is where that goal most visibly breaks.

## What a person waits for comes first

Whatever makes someone wait, on a body people commonly make, is P1 at
least (Ev, in chat, 2026-12-26). A mesh is made again for every body that
an edit changes, so its time is the delay between the edit and the
picture. Measured on 2026-12-26 over the tour's bodies (figures in
`log.md`): analytic parts mesh in milliseconds, and the wait is on spline
walls. So the slate opens with them, in two lanes that touch different
code:

1. **The certificate's time.**
   `a-rational-spline-faces-certificate-is-built-again-at-every-tessellation`,
   then `the-chord-schedules-search-costs-near-half-a-small-bodys-meshing-call`
   if a fresh measurement still shows the cost.
2. **The lattice's size.**
   `a-wall-ruled-to-one-point-meshes-far-finer-than-its-certificate-needs`,
   `rational-wall-cell-grid-costs-more-than-the-whole-patch-schedule` and
   `a-long-helical-wall-meshes-far-under-its-delta`, one lane, since all
   three are `mesh::nurbs_cert`'s row schedule. The lattice share
   (`the-nurbs-lattice-share-is-not-chosen-by-measurement`, P2) is chosen
   by measurement after them, since they move what it would measure.

## The rest of the slate

- **Reach.** Faces no lane meshes: a (chart, boundary) pair the
  trimmed lane has no arm for (a torus or plane face bounded by a
  spiric, a cone face cut by a conic, a sphere face bounded by a
  spline), a ring on a curved face, a sphere face around or near a
  chart pole, a thin arc-bounded planar face.
- **Sizing.** The density each lattice emits and what proves it: the
  one-count grid axes, the arms that size at `UNPROVED_HEADROOM` for
  want of a theorem, split rims, the NURBS lattice's share, rows and
  cells, and one δ for a whole body.

- **Honesty** (TESSLIE's charter). The mesh answers `Ok`, or panics, where
  it should refuse or mesh right, and refusals whose words name the wrong
  cause.
- **Arithmetic** (CHORD's charter). A certified sup multiplied by a span
  in plain `f64` is an uncertified number with a certificate's name:
  `chord-count-arithmetic-is-plain-f64-across-every-speed-arm` leads
  these. The measured-floor rows (`S236`, `S237`) are one unit. A wrong
  number here is a confident one, which weighs towards a full review.

A new arm lands with its theorem or with its headroom filed, so a reach
unit reads the sizing rows of the lane it extends before it is specced.

## The chart lane

The reach rows are one gap (the 2026-11-14 measurement, in `log.md`): a curved face is routed on the kinds of its outer loop's carriers, the trimmed lane constructs three arms, and both curved lanes return at a ring. Two designers weighed what a non-rectangular curved face is meshed from and reached the same final state independently; their reports are in the body of the PR that wrote this section.

**The final state.** One lane meshes every non-planar face: today's trimmed lane, with what it holds per arm factored out.

- **The face's domain is read from the body, every loop.** A loop's lift is its stored chart images placed end to end; the domain is the outer loop's lift less the rings'. Boundary points are the shared chord points, interior points are a lattice, and inside or outside is the planar lane's even-odd count.
- **A chart is one table row**: lattice steps for a target, the per-triangle certificate, the metric the triangulation runs in, its singular rows, its outward normal.
- **A boundary image carries three facts**: its value at a parameter, a box over a span, a speed bound per chart axis over a span. The chord pass has one rule for every face.
- **The sizing theorem factors the same way**: a cell bound per chart, which exists, and a containment lemma per kind of boundary run. A run on a chart iso line gets a lattice line and sizes at δ; a run that crosses lattice lines sizes at the one named `UNPROVED_HEADROOM` until its lemma is proved.

So it is charts plus images, not charts times images, and a face is never routed by what kind of curve bounds it.

**The units, in order.** Units 1 to 4 turn refusals into meshes and move nothing the mesh emits today; unit 6 moves every swept face's mesh once.

| | unit | closes |
|---|---|---|
| 1 | `one-chord-rule-over-each-boundary-images-speed-bound` | |
| 2 | `one-chart-table-and-the-lane-takes-every-analytic-chart` | torus × spiric, cone × ellipse |
| 3 | `a-curved-faces-domain-is-read-from-every-loop` | the ring guards; rings on a cylinder, cone, sphere and torus, which it routes to the chart lane |
| 4 | `a-curved-face-is-routed-by-its-domain-not-its-carriers` | the notch; the carrier-kind predicates |
| 4b | `a-boundary-run-on-a-chart-iso-line-gets-a-lattice-line` | re-scoped on its measurement (2026-11-23): the chart lane's cylinder arm lays no rows, and a cylinder triangle its certificate refuses gets the lane's correction (PR 7526) |
| 5 | `one-containment-lemma-for-an-oblique-boundary` | three missing-theorem rows; independent of 2 to 4 |
| 4c | `a-ruled-face-with-a-split-side-meshes-at-the-density-of-the-face-without-it` | the rows the chart lane lays on a cylinder or cone face with a split side, and its headroom there: three cures measured (no rows with refinement on the certificate; one held edge per split side; a walk of the face's rows), then one built; after the interim route (PR 7049, merged) |
| 6 | `rectangle-faces-move-to-the-chart-lane` | the curved lane: every non-planar face is meshed by the chart lane from its stored lift, a two-row cylinder or cone face walked and every other face on the lattice; the second copy of each chart's lattice and of a loop's place in its chart; after 4c |

**The page and the lanes.** The rule of `crates/mesh/README.md` `[mesh.sizing]` names no lane: each chart's lattice step comes from its cell bound. Its rim-chord bullet still names the curved lane's reader, and is re-worded with unit 6, which retires it. What a cone face the walk does not take should lay is a design question of its own (`a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`); until it is answered the page lists those rows as a debt. Lattice faces joined through shared rims (a run) divide the turn about their axis once, rims and lattices together (`crates/mesh/src/division.rs`); that and the chord lens cut are the page's two rules for a fold over a rim's chord, and `a-slanted-cut-of-a-thin-torus-tube-refuses-folded` is a fold neither cures.

**Not this design.** A section spline with a full-multiplicity knot and the turned ball's pole entry are separate defects with their own rows. The interior-pole form Ev tabled is not needed: a loop that does not close refuses in one place, which is where it would be taught if reopened.

## Ratified ground (cited, not re-litigated)

- `docs/DESIGN.md` `[tolerance.chordal]` and `crates/mesh/README.md`
  `[mesh.sizing]`.
- D9's byte-identical replay; D2's typed refusals; structural rungs
  only, never an inferred one.
- Ev's ruling on PR 5913 (DESIGN `[topology]`): every face chart and
  edge carrier is C¹ strictly inside its cell, and no reader carries a
  crease arm. A row whose fix would teach a lane more about creases
  waits on the construction that removes the crease instead.

## Process

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch. A row filed
weeks ago is measured before it is built against.

No exit criteria are set: the track is handed back when its P0 and P1
rows are done.
